//! Geração das listas finais a partir das fontes manuais e do ranking.

use std::collections::HashSet;

use crate::normalizar::dobrar_acentos;
use crate::ranquear::Linha;
use crate::url_termos::Tipo;

pub const TOP_1K: usize = 1_000;
pub const TOP_10K: usize = 10_000;

/// Plural de uma palavra simples em português (já sem acento). Devolve `None` para termos
/// compostos, siglas curtas, termos que já estão no plural e terminações sem regra segura.
#[must_use]
pub fn plural(palavra: &str) -> Option<String> {
    const EXCECOES_AO: [&str; 6] = ["cidadao", "orgao", "irmao", "mao", "pao", "chao"];
    // Anglicismos e siglas lidas como palavra, que não seguem as regras do português.
    const SEM_PLURAL: [&str; 8] = [
        "banner",
        "newsletter",
        "enem",
        "iptu",
        "danfe",
        "sefaz",
        "ibge",
        "esocial",
    ];
    if SEM_PLURAL.contains(&palavra) {
        return None;
    }
    if palavra.chars().count() <= 3 || !palavra.chars().all(|c| c.is_ascii_lowercase()) {
        return None;
    }
    if palavra.ends_with('s') {
        return None;
    }
    if EXCECOES_AO.contains(&palavra) {
        return Some(format!("{palavra}s"));
    }
    let radical = |n: usize| &palavra[..palavra.len() - n];
    if palavra.ends_with("ao") {
        return Some(format!("{}oes", radical(2)));
    }
    if palavra.ends_with('m') {
        return Some(format!("{}ns", radical(1)));
    }
    if palavra.ends_with(['r', 'z']) {
        return Some(format!("{palavra}es"));
    }
    if palavra.ends_with(['a', 'e', 'o', 'u', 'n']) {
        return Some(format!("{palavra}s"));
    }
    if ["al", "el", "ol", "ul"]
        .iter()
        .any(|f| palavra.ends_with(f))
    {
        return Some(format!("{}is", radical(1)));
    }
    None
}

/// Variações de um termo manual, conforme o tipo.
///
/// Caminhos: sem acento, hífen, sublinhado e junto, e plural simples.
/// Parâmetros: sem acento, `snake_case` para `camelCase` e junto (sem plural: `cpfs` seria ruído).
#[must_use]
pub fn variacoes(termo: &str, tipo: Tipo, com_plural: bool) -> Vec<String> {
    let sem_acento = dobrar_acentos(termo);
    let mut v = vec![sem_acento.clone()];
    match tipo {
        Tipo::Caminho => {
            for sep in ['-', '_'] {
                if sem_acento.contains(sep) {
                    v.push(sem_acento.replace(sep, "-"));
                    v.push(sem_acento.replace(sep, "_"));
                    v.push(sem_acento.replace(sep, ""));
                }
            }
            if com_plural {
                v.extend(plural(&sem_acento));
            }
        }
        Tipo::Parametro => {
            if sem_acento.contains('_') {
                let mut partes = sem_acento.split('_').filter(|p| !p.is_empty());
                let mut camel = partes.next().unwrap_or_default().to_owned();
                for p in partes {
                    let mut c = p.chars();
                    if let Some(primeira) = c.next() {
                        camel.extend(primeira.to_uppercase());
                        camel.push_str(c.as_str());
                    }
                }
                v.push(camel);
                v.push(sem_acento.replace('_', ""));
                v.push(sem_acento.replace('_', "-"));
            }
        }
    }
    v
}

/// Termo escrito à mão e se ele aceita variação de plural (nomes de marcas e produtos não aceitam).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Manual {
    pub termo: String,
    pub com_plural: bool,
}

/// Lê um arquivo manual. A linha `#! sem-plural` desliga o plural para todo o arquivo.
#[must_use]
pub fn ler_manuais(texto: &str) -> Vec<Manual> {
    let com_plural = !texto.lines().any(|l| l.trim() == "#! sem-plural");
    ler_termos(texto)
        .into_iter()
        .map(|termo| Manual { termo, com_plural })
        .collect()
}

/// Monta a lista: termos manuais primeiro, depois os ranqueados, depois as variações dos manuais.
/// Sem duplicadas, sem linhas vazias, na ordem de relevância.
#[must_use]
pub fn montar(manuais: &[Manual], ranking: &[Linha], tipo: Tipo) -> Vec<String> {
    let mut vistos = HashSet::new();
    let mut saida = Vec::new();
    let mut adicionar = |t: String| {
        let t = t.trim().to_owned();
        if !t.is_empty() && vistos.insert(t.clone()) {
            saida.push(t);
        }
    };
    for m in manuais {
        adicionar(m.termo.to_lowercase());
    }
    for l in ranking.iter().filter(|l| l.tipo == tipo) {
        adicionar(l.termo.clone());
    }
    for m in manuais {
        for v in variacoes(&m.termo, tipo, m.com_plural) {
            adicionar(v);
        }
    }
    saida
}

/// Lê termos manuais: uma linha por termo, ignorando vazias e comentários (`#`).
#[must_use]
pub fn ler_termos(texto: &str) -> Vec<String> {
    texto
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .map(str::to_owned)
        .collect()
}

/// Conteúdo de um arquivo de lista: uma linha por termo, LF, com quebra de linha final.
#[must_use]
pub fn como_arquivo(termos: &[String]) -> String {
    if termos.is_empty() {
        return String::new();
    }
    let mut s = termos.join("\n");
    s.push('\n');
    s
}

#[cfg(test)]
mod testes {
    use super::*;

    fn manuais(termos: &[&str], com_plural: bool) -> Vec<Manual> {
        termos
            .iter()
            .map(|t| Manual {
                termo: (*t).to_owned(),
                com_plural,
            })
            .collect()
    }

    #[test]
    fn marcas_nao_ganham_plural_e_anglicismos_tambem_nao() {
        let m = ler_manuais("#! sem-plural\ncielo\ngetnet\n");
        assert!(m.iter().all(|x| !x.com_plural));
        let lista = montar(&m, &[], Tipo::Caminho);
        assert_eq!(lista, ["cielo", "getnet"]);
        assert_eq!(plural("banner"), None);
        assert_eq!(plural("enem"), None);
        assert!(ler_manuais("boleto\n")[0].com_plural);
    }

    fn linha(t: &str, tipo: Tipo, d: usize) -> Linha {
        Linha {
            tipo,
            termo: t.into(),
            ocorrencias: 10,
            dominios: d,
        }
    }

    #[test]
    fn manuais_primeiro_depois_ranking_depois_variacoes() {
        let manuais = manuais(&["relatório", "nota-fiscal"], true);
        let ranking = vec![
            linha("painel", Tipo::Caminho, 9),
            linha("pagina", Tipo::Parametro, 9),
        ];
        let lista = montar(&manuais, &ranking, Tipo::Caminho);
        assert_eq!(&lista[..3], ["relatório", "nota-fiscal", "painel"]);
        assert!(lista.contains(&"relatorio".to_owned()));
        assert!(lista.contains(&"nota_fiscal".to_owned()));
        assert!(lista.contains(&"notafiscal".to_owned()));
        assert!(
            !lista.contains(&"pagina".to_owned()),
            "parâmetro não entra na lista de caminhos"
        );
    }

    #[test]
    fn plural_segue_as_regras_do_portugues() {
        let casos = [
            ("cupom", "cupons"),
            ("promocao", "promocoes"),
            ("vendedor", "vendedores"),
            ("hospital", "hospitais"),
            ("nivel", "niveis"),
            ("cidadao", "cidadaos"),
            ("produto", "produtos"),
        ];
        for (singular, esperado) in casos {
            assert_eq!(plural(singular).as_deref(), Some(esperado), "{singular}");
        }
        for sem_plural in ["cep", "pedidos", "sala-virtual", "pix", "iss"] {
            assert_eq!(plural(sem_plural), None, "{sem_plural}");
        }
    }

    #[test]
    fn parametros_ganham_camel_case_e_nao_plural() {
        let v = variacoes("pedido_id", Tipo::Parametro, true);
        assert!(v.contains(&"pedidoId".to_owned()));
        assert!(v.contains(&"pedidoid".to_owned()));
        assert!(!variacoes("cpf", Tipo::Parametro, true).contains(&"cpfs".to_owned()));
        assert!(variacoes("produto", Tipo::Caminho, true).contains(&"produtos".to_owned()));
    }

    #[test]
    fn nao_repete_termos() {
        let manuais = manuais(&["painel", "Painel"], true);
        let lista = montar(
            &manuais,
            &[linha("painel", Tipo::Caminho, 5)],
            Tipo::Caminho,
        );
        let mut unicas = lista.clone();
        unicas.sort();
        unicas.dedup();
        assert_eq!(lista.len(), unicas.len());
    }

    #[test]
    fn arquivo_vazio_quando_sem_termos() {
        assert_eq!(como_arquivo(&[]), "");
        assert_eq!(como_arquivo(&["a".into(), "b".into()]), "a\nb\n");
    }

    #[test]
    fn le_termos_ignorando_comentarios() {
        assert_eq!(ler_termos("# c\n\nboleto\n  pix \n"), ["boleto", "pix"]);
    }
}
