//! CLI `wlbr`.

use std::fmt::Write as _;
use std::fs;
use std::io::{BufWriter, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::Duration;

use anyhow::{Context, Result, bail};
use clap::{Parser, Subcommand};
use wlbr::coletar::{self, CDX_PADRAO, Opcoes, Resumo};
use wlbr::combine::{COMBINED_LIST, is_in_sync, write_combined};
use wlbr::config::{ler_coleta, ler_dominios, ler_stoplist};
use wlbr::dados::Registro;
use wlbr::diff::{comparar, termos_do_diretorio};
use wlbr::gerar::{Manual, TOP_1K, TOP_10K, como_arquivo, ler_manuais, ler_termos, montar};
use wlbr::normalizar::normalizar_termo;
use wlbr::pii::contem_dado_pessoal;
use wlbr::ranquear::{Linha, ranquear};
use wlbr::url_termos::Tipo;
use wlbr::verificar::verificar_diretorios;

#[derive(Parser)]
#[command(
    name = "wlbr",
    version,
    about = "Wordlists em pt-BR: coleta, filtro, ranking e geração"
)]
struct Cli {
    /// Raiz do repositório das listas.
    #[arg(long, global = true, default_value = ".")]
    raiz: PathBuf,
    #[command(subcommand)]
    comando: Comando,
}

#[derive(Subcommand)]
enum Comando {
    /// Coleta URLs arquivadas no Wayback Machine e grava só os termos (nunca URLs completas).
    Coletar {
        /// Coleta só este setor.
        #[arg(long)]
        setor: Option<String>,
        /// Endereço do CDX (útil para testes).
        #[arg(long, default_value = CDX_PADRAO)]
        base_url: String,
        /// Pausa entre requisições, em ms (padrão: `config/coleta.toml`).
        #[arg(long)]
        pausa_ms: Option<u64>,
    },
    /// Normaliza os termos coletados e aplica as regras de corte e a stoplist.
    Normalizar,
    /// Conta a frequência dos termos e escreve `ranking/ranking.tsv`.
    Ranquear,
    /// Gera as listas finais a partir de `setores/` e do ranking.
    Gerar {
        /// Não escreve: falha se os arquivos commitados diferirem do que seria gerado.
        #[arg(long)]
        verificar: bool,
    },
    /// Checagens de qualidade das listas (duplicadas, vazias, UTF-8, LF, dados pessoais).
    Verificar,
    #[command(
        about = "Junta a lista própria, o raft e o SecLists em combined/directories.txt (GPL-3.0 ou posterior)"
    )]
    Combine {
        #[arg(
            long,
            help = "Não escreve: falha se o arquivo commitado diferir do que seria gerado"
        )]
        check: bool,
    },
    /// Compara uma lista com o `SecLists`.
    Diff {
        /// Diretório local do `SecLists` (commit fixado).
        #[arg(long)]
        seclists: PathBuf,
        /// Arquivo de lista a comparar.
        #[arg(long)]
        lista: PathBuf,
    },
    /// Roda o ffuf contra os alvos de teste. Ainda não implementado.
    Benchmark,
}

#[tokio::main]
async fn main() -> ExitCode {
    let cli = Cli::parse();
    match executar(cli).await {
        Ok(codigo) => codigo,
        Err(e) => {
            eprintln!("erro: {e:#}");
            ExitCode::from(1)
        }
    }
}

async fn executar(cli: Cli) -> Result<ExitCode> {
    let raiz = cli.raiz;
    match cli.comando {
        Comando::Coletar {
            setor,
            base_url,
            pausa_ms,
        } => cmd_coletar(&raiz, setor.as_deref(), base_url, pausa_ms).await?,
        Comando::Normalizar => cmd_normalizar(&raiz)?,
        Comando::Ranquear => cmd_ranquear(&raiz)?,
        Comando::Gerar { verificar } => return cmd_gerar(&raiz, verificar),
        Comando::Verificar => return cmd_verificar(&raiz),
        Comando::Combine { check } => return run_combine(&raiz, check),
        Comando::Diff { seclists, lista } => cmd_diff(&seclists, &lista)?,
        Comando::Benchmark => {
            eprintln!(
                "benchmark ainda não implementado: planejado para rodar o ffuf contra tests/alvos/ (ver roadmap 01)"
            );
            return Ok(ExitCode::from(2));
        }
    }
    Ok(ExitCode::SUCCESS)
}

async fn cmd_coletar(
    raiz: &Path,
    setor: Option<&str>,
    base_url: String,
    pausa_ms: Option<u64>,
) -> Result<()> {
    let cfg = ler_coleta(&raiz.join("config/coleta.toml"))?;
    let dominios = ler_dominios(&raiz.join("config/dominios.toml"))?;
    let op = Opcoes {
        base_url,
        pausa: Duration::from_millis(pausa_ms.unwrap_or(cfg.coleta.pausa_ms)),
        max_paginas: cfg.coleta.max_paginas,
        max_tentativas: cfg.coleta.max_tentativas,
    };
    let selecionados: Vec<_> = dominios
        .setores
        .iter()
        .filter(|s| setor.is_none_or(|n| n == s.nome))
        .collect();
    if selecionados.iter().all(|s| s.dominios.is_empty()) {
        bail!(
            "nenhum domínio configurado em config/dominios.toml; escolha a amostra antes de coletar"
        );
    }
    let saida_dir = raiz.join("dados/brutos");
    fs::create_dir_all(&saida_dir)?;
    let cliente = coletar::criar_cliente()?;
    let mut total = Resumo::default();
    for s in selecionados {
        if s.dominios.len() > s.cota {
            bail!(
                "setor {} tem {} domínios, acima da cota de {}",
                s.nome,
                s.dominios.len(),
                s.cota
            );
        }
        let mut arquivo =
            BufWriter::new(fs::File::create(saida_dir.join(format!("{}.tsv", s.nome)))?);
        for d in &s.dominios {
            eprintln!("coletando {d} ({})", s.nome);
            let r = coletar::coletar_dominio(&cliente, &op, d, &mut arquivo).await?;
            total.somar(r);
        }
        arquivo.flush()?;
    }
    eprintln!(
        "coleta concluída: {} URLs vistas, {} descartadas por dado pessoal, {} termos gravados",
        total.urls, total.descartadas_dado_pessoal, total.termos
    );
    Ok(())
}

fn ler_registros(dir: &Path) -> Result<Vec<Registro>> {
    let mut arquivos: Vec<_> = fs::read_dir(dir)
        .with_context(|| format!("lendo {} (rode `wlbr coletar` antes)", dir.display()))?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|e| e == "tsv"))
        .collect();
    arquivos.sort();
    let mut registros = Vec::new();
    for a in arquivos {
        for (i, linha) in fs::read_to_string(&a)?.lines().enumerate() {
            registros.push(
                Registro::de_linha(linha).with_context(|| format!("{}:{}", a.display(), i + 1))?,
            );
        }
    }
    Ok(registros)
}

fn cmd_normalizar(raiz: &Path) -> Result<()> {
    let cfg = ler_coleta(&raiz.join("config/coleta.toml"))?;
    let stop = ler_stoplist(&raiz.join("config/stoplist.txt"))?;
    let registros = ler_registros(&raiz.join("dados/brutos"))?;
    let total = registros.len();
    let mut saida = String::new();
    let mut mantidos = 0usize;
    for r in registros {
        if contem_dado_pessoal(&r.termo) {
            continue;
        }
        if let Some(termo) = normalizar_termo(&r.termo, &cfg.regras, &stop) {
            saida.push_str(&Registro { termo, ..r }.para_linha());
            saida.push('\n');
            mantidos += 1;
        }
    }
    fs::create_dir_all(raiz.join("dados"))?;
    fs::write(raiz.join("dados/normalizados.tsv"), saida)?;
    eprintln!("normalização: {mantidos} de {total} registros mantidos");
    Ok(())
}

fn cmd_ranquear(raiz: &Path) -> Result<()> {
    let cfg = ler_coleta(&raiz.join("config/coleta.toml"))?;
    let texto = fs::read_to_string(raiz.join("dados/normalizados.tsv"))
        .context("lendo dados/normalizados.tsv (rode `wlbr normalizar` antes)")?;
    let registros = texto
        .lines()
        .map(Registro::de_linha)
        .collect::<Result<Vec<_>>>()?;
    let linhas = ranquear(&registros, &cfg.regras);
    let mut saida = String::new();
    for l in &linhas {
        writeln!(
            saida,
            "{}\t{}\t{}\t{}",
            l.tipo.como_str(),
            l.termo,
            l.ocorrencias,
            l.dominios
        )?;
    }
    fs::create_dir_all(raiz.join("ranking"))?;
    fs::write(raiz.join("ranking/ranking.tsv"), saida)?;
    eprintln!("ranking: {} termos acima dos cortes", linhas.len());
    Ok(())
}

fn ler_ranking(raiz: &Path) -> Result<Vec<Linha>> {
    let caminho = raiz.join("ranking/ranking.tsv");
    if !caminho.exists() {
        return Ok(Vec::new());
    }
    let mut linhas = Vec::new();
    for (i, l) in fs::read_to_string(&caminho)?.lines().enumerate() {
        let p: Vec<_> = l.split('\t').collect();
        let [tipo, termo, oc, dom] = p[..] else {
            bail!("{}:{}: formato inválido", caminho.display(), i + 1)
        };
        let tipo = Tipo::de_str(tipo)
            .with_context(|| format!("{}:{}: tipo inválido", caminho.display(), i + 1))?;
        linhas.push(Linha {
            tipo,
            termo: termo.to_owned(),
            ocorrencias: oc.parse()?,
            dominios: dom.parse()?,
        });
    }
    Ok(linhas)
}

fn ler_arquivos_manuais(arquivos: &[PathBuf]) -> Result<Vec<Manual>> {
    let mut termos = Vec::new();
    for a in arquivos {
        termos.extend(ler_manuais(
            &fs::read_to_string(a).with_context(|| format!("lendo {}", a.display()))?,
        ));
    }
    Ok(termos)
}

fn arquivos_txt(dir: &Path) -> Result<Vec<PathBuf>> {
    if !dir.exists() {
        return Ok(Vec::new());
    }
    let mut v: Vec<_> = fs::read_dir(dir)?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|e| e == "txt"))
        .collect();
    v.sort();
    Ok(v)
}

/// Lista de `(caminho relativo, conteúdo)` que o `gerar` produz.
fn calcular_saidas(raiz: &Path) -> Result<Vec<(PathBuf, String)>> {
    let ranking = ler_ranking(raiz)?;
    let por_tipo = [
        (
            Tipo::Caminho,
            arquivos_txt(&raiz.join("setores"))?,
            "conteudo",
            "diretorios",
        ),
        (
            Tipo::Parametro,
            arquivos_txt(&raiz.join("sementes"))?,
            "parametros",
            "parametros",
        ),
    ];
    let mut saidas = Vec::new();
    for (tipo, fontes, pasta, nome) in por_tipo {
        let fontes: Vec<_> = if tipo == Tipo::Parametro {
            fontes
                .into_iter()
                .filter(|p| p.file_name().is_some_and(|n| n == "parametros.txt"))
                .collect()
        } else {
            fontes
        };
        let lista = montar(&ler_arquivos_manuais(&fontes)?, &ranking, tipo);
        if lista.is_empty() {
            continue;
        }
        let rel = |sufixo: &str| PathBuf::from(pasta).join(format!("{nome}{sufixo}.txt"));
        saidas.push((rel(""), como_arquivo(&lista)));
        // Só vale ter uma versão menor quando ela de fato é menor que a lista completa.
        if lista.len() > TOP_10K {
            saidas.push((rel("-top10k"), como_arquivo(&lista[..TOP_10K])));
        }
        if lista.len() > TOP_1K {
            saidas.push((rel("-top1k"), como_arquivo(&lista[..TOP_1K])));
        }
    }
    Ok(saidas)
}

fn cmd_gerar(raiz: &Path, verificar: bool) -> Result<ExitCode> {
    let saidas = calcular_saidas(raiz)?;
    if verificar {
        let mut fora = Vec::new();
        for (rel, conteudo) in &saidas {
            if fs::read_to_string(raiz.join(rel)).ok().as_deref() != Some(conteudo.as_str()) {
                fora.push(rel.display().to_string());
            }
        }
        if fora.is_empty() {
            eprintln!("listas geradas em sincronia");
            return Ok(ExitCode::SUCCESS);
        }
        eprintln!("fora de sincronia (rode `wlbr gerar`): {}", fora.join(", "));
        return Ok(ExitCode::from(1));
    }
    for (rel, conteudo) in &saidas {
        let destino = raiz.join(rel);
        if let Some(pai) = destino.parent() {
            fs::create_dir_all(pai)?;
        }
        fs::write(&destino, conteudo)?;
        eprintln!(
            "escrito {} ({} linhas)",
            rel.display(),
            conteudo.lines().count()
        );
    }
    if saidas.is_empty() {
        eprintln!("nada a gerar: setores/ e ranking/ não têm termos");
    }
    Ok(ExitCode::SUCCESS)
}

fn run_combine(root: &Path, check: bool) -> Result<ExitCode> {
    if !check {
        let (_, lines) = write_combined(root)?;
        eprintln!("escrito {COMBINED_LIST} ({lines} linhas)");
        return Ok(ExitCode::SUCCESS);
    }
    if is_in_sync(root)? {
        eprintln!("lista combinada em sincronia");
        return Ok(ExitCode::SUCCESS);
    }
    eprintln!("fora de sincronia (rode `wlbr combine`): {COMBINED_LIST}");
    Ok(ExitCode::from(1))
}

fn cmd_verificar(raiz: &Path) -> Result<ExitCode> {
    let pastas = [
        "setores",
        "sementes",
        "conteudo",
        "parametros",
        "api",
        "subdominios",
        "frameworks",
        "combined",
    ];
    let caminhos: Vec<PathBuf> = pastas.iter().map(|p| raiz.join(p)).collect();
    let refs: Vec<&Path> = caminhos.iter().map(PathBuf::as_path).collect();
    let problemas = verificar_diretorios(&refs)?;
    if problemas.is_empty() {
        eprintln!("listas ok");
        return Ok(ExitCode::SUCCESS);
    }
    for (arquivo, problema) in &problemas {
        eprintln!("{arquivo}: {problema}");
    }
    eprintln!("{} problema(s) encontrado(s)", problemas.len());
    Ok(ExitCode::from(1))
}

fn cmd_diff(seclists: &Path, lista: &Path) -> Result<()> {
    let sec = termos_do_diretorio(seclists)?;
    let termos = ler_termos(
        &fs::read_to_string(lista).with_context(|| format!("lendo {}", lista.display()))?,
    );
    let c = comparar(&termos, &sec);
    println!("| Lista | Termos | Já no `SecLists` | Novos | Sobreposição |");
    println!("| --- | --- | --- | --- | --- |");
    println!(
        "| `{}` | {} | {} | {} | {:.1}% |",
        lista.display(),
        c.total,
        c.ja_cobertos,
        c.novos.len(),
        c.sobreposicao()
    );
    Ok(())
}
