//! Coleta passiva de URLs arquivadas pela API CDX do Wayback Machine.
//!
//! Salvaguardas, vindas de `docs/legal.md`:
//! - o filtro de dados pessoais roda **antes** de qualquer escrita em disco: a URL com dado pessoal
//!   é descartada em memória, e só nomes de caminho e de parâmetro são gravados;
//! - paginação por `page`, pausa entre requisições e espera crescente em `429` e `503`;
//! - só domínios `.br`.

use std::io::Write;
use std::time::Duration;

use anyhow::{Context, Result, bail};
use reqwest::{Client, StatusCode};
use url::Url;

use crate::dados::Registro;
use crate::pii::contem_dado_pessoal;
use crate::url_termos::extrair;

pub const CDX_PADRAO: &str = "https://web.archive.org/cdx/search/cdx";
pub const USER_AGENT: &str = concat!(
    "wlbr/",
    env!("CARGO_PKG_VERSION"),
    " (pesquisa de vocabulario agregado; https://github.com/murilobarbosa2002/wordlists-pt-br)"
);

#[derive(Debug, Clone)]
pub struct Opcoes {
    pub base_url: String,
    pub pausa: Duration,
    pub max_paginas: u32,
    pub max_tentativas: u32,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Resumo {
    pub urls: usize,
    pub descartadas_dado_pessoal: usize,
    pub termos: usize,
}

impl Resumo {
    pub fn somar(&mut self, outro: Resumo) {
        self.urls += outro.urls;
        self.descartadas_dado_pessoal += outro.descartadas_dado_pessoal;
        self.termos += outro.termos;
    }
}

pub fn criar_cliente() -> Result<Client> {
    Client::builder()
        .user_agent(USER_AGENT)
        .timeout(Duration::from_secs(60))
        .build()
        .context("criando cliente HTTP")
}

fn dominio_permitido(dominio: &str) -> bool {
    dominio.len() > 3
        && dominio
            .rsplit('.')
            .next()
            .is_some_and(|tld| tld.eq_ignore_ascii_case("br"))
        && dominio
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-')
}

async fn buscar_pagina(
    cliente: &Client,
    op: &Opcoes,
    dominio: &str,
    pagina: u32,
) -> Result<String> {
    let pagina = pagina.to_string();
    let url = Url::parse_with_params(
        &op.base_url,
        &[
            ("url", dominio),
            ("matchType", "domain"),
            ("fl", "original"),
            ("collapse", "urlkey"),
            ("filter", "statuscode:200"),
            ("output", "txt"),
            ("page", pagina.as_str()),
        ],
    )
    .context("montando a URL do CDX")?;

    for tentativa in 0..op.max_tentativas {
        let resposta = cliente
            .get(url.clone())
            .send()
            .await
            .context("requisição ao CDX")?;
        let status = resposta.status();
        if status == StatusCode::TOO_MANY_REQUESTS || status == StatusCode::SERVICE_UNAVAILABLE {
            let indicada = resposta
                .headers()
                .get("retry-after")
                .and_then(|v| v.to_str().ok())
                .and_then(|v| v.parse::<u64>().ok())
                .map(Duration::from_secs);
            let espera = indicada
                .unwrap_or_else(|| op.pausa.saturating_mul(2u32.saturating_pow(tentativa + 1)));
            eprintln!(
                "aviso: CDX respondeu {status}; aguardando {espera:?} (tentativa {}/{})",
                tentativa + 1,
                op.max_tentativas
            );
            tokio::time::sleep(espera).await;
            continue;
        }
        if !status.is_success() {
            bail!("CDX respondeu {status} para {dominio} (página {pagina})");
        }
        return resposta.text().await.context("lendo a resposta do CDX");
    }
    bail!(
        "CDX segue limitando as requisições para {dominio}; abortando para não pressionar o servidor"
    )
}

/// Processa as linhas de uma página: descarta URLs com dado pessoal e grava só os termos.
pub fn processar_linhas(dominio: &str, corpo: &str, saida: &mut impl Write) -> Result<Resumo> {
    let mut resumo = Resumo::default();
    for url in corpo.lines().map(str::trim).filter(|l| !l.is_empty()) {
        resumo.urls += 1;
        if contem_dado_pessoal(url) {
            resumo.descartadas_dado_pessoal += 1;
            continue;
        }
        for (tipo, termo) in extrair(url) {
            let registro = Registro {
                dominio: dominio.to_owned(),
                tipo,
                termo,
            };
            writeln!(saida, "{}", registro.para_linha())?;
            resumo.termos += 1;
        }
    }
    Ok(resumo)
}

/// Coleta todas as páginas de um domínio, com pausa entre requisições.
pub async fn coletar_dominio(
    cliente: &Client,
    op: &Opcoes,
    dominio: &str,
    saida: &mut impl Write,
) -> Result<Resumo> {
    if !dominio_permitido(dominio) {
        bail!("domínio recusado (só domínios .br com letras, números, ponto e hífen): {dominio}");
    }
    let mut total = Resumo::default();
    for pagina in 0..op.max_paginas {
        if pagina > 0 {
            tokio::time::sleep(op.pausa).await;
        }
        let corpo = buscar_pagina(cliente, op, dominio, pagina).await?;
        if corpo.trim().is_empty() {
            break;
        }
        total.somar(processar_linhas(dominio, &corpo, saida)?);
    }
    Ok(total)
}

#[cfg(test)]
mod testes {
    use wiremock::matchers::{method, query_param};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    use super::*;

    fn opcoes(base: String) -> Opcoes {
        Opcoes {
            base_url: base,
            pausa: Duration::from_millis(1),
            max_paginas: 5,
            max_tentativas: 3,
        }
    }

    #[test]
    fn descarta_dado_pessoal_antes_de_gravar() {
        let corpo = "http://x.gov.br/painel/relatorios?pagina=2\nhttp://x.gov.br/cliente/529.982.247-25\nhttp://x.gov.br/c?e=a%40b.com.br\n";
        let mut saida = Vec::new();
        let r = processar_linhas("x.gov.br", corpo, &mut saida).unwrap();
        let texto = String::from_utf8(saida).unwrap();
        assert_eq!(r.urls, 3);
        assert_eq!(r.descartadas_dado_pessoal, 2);
        assert_eq!(
            texto,
            "x.gov.br\tcaminho\tpainel\nx.gov.br\tcaminho\trelatorios\nx.gov.br\tparametro\tpagina\n"
        );
        assert!(!texto.contains("529"), "o CPF não pode chegar à saída");
    }

    #[tokio::test]
    async fn pagina_ate_resposta_vazia() {
        let servidor = MockServer::start().await;
        Mock::given(method("GET"))
            .and(query_param("page", "0"))
            .respond_with(ResponseTemplate::new(200).set_body_string("http://x.gov.br/painel\n"))
            .mount(&servidor)
            .await;
        Mock::given(method("GET"))
            .and(query_param("page", "1"))
            .respond_with(ResponseTemplate::new(200).set_body_string("http://x.gov.br/admin\n"))
            .mount(&servidor)
            .await;
        Mock::given(method("GET"))
            .and(query_param("page", "2"))
            .respond_with(ResponseTemplate::new(200).set_body_string(""))
            .mount(&servidor)
            .await;

        let mut saida = Vec::new();
        let r = coletar_dominio(
            &criar_cliente().unwrap(),
            &opcoes(servidor.uri()),
            "x.gov.br",
            &mut saida,
        )
        .await
        .unwrap();
        assert_eq!(r.urls, 2);
        assert_eq!(
            String::from_utf8(saida).unwrap(),
            "x.gov.br\tcaminho\tpainel\nx.gov.br\tcaminho\tadmin\n"
        );
    }

    #[tokio::test]
    async fn respeita_429_e_tenta_de_novo() {
        let servidor = MockServer::start().await;
        Mock::given(method("GET"))
            .and(query_param("page", "0"))
            .respond_with(ResponseTemplate::new(429).insert_header("retry-after", "0"))
            .up_to_n_times(1)
            .mount(&servidor)
            .await;
        Mock::given(method("GET"))
            .and(query_param("page", "0"))
            .respond_with(ResponseTemplate::new(200).set_body_string("http://x.gov.br/painel\n"))
            .mount(&servidor)
            .await;
        Mock::given(method("GET"))
            .and(query_param("page", "1"))
            .respond_with(ResponseTemplate::new(200).set_body_string(""))
            .mount(&servidor)
            .await;

        let mut saida = Vec::new();
        let r = coletar_dominio(
            &criar_cliente().unwrap(),
            &opcoes(servidor.uri()),
            "x.gov.br",
            &mut saida,
        )
        .await
        .unwrap();
        assert_eq!(r.urls, 1);
    }

    #[tokio::test]
    async fn desiste_se_o_servidor_segue_limitando() {
        let servidor = MockServer::start().await;
        Mock::given(method("GET"))
            .respond_with(ResponseTemplate::new(429).insert_header("retry-after", "0"))
            .mount(&servidor)
            .await;
        let mut saida = Vec::new();
        let erro = coletar_dominio(
            &criar_cliente().unwrap(),
            &opcoes(servidor.uri()),
            "x.gov.br",
            &mut saida,
        )
        .await
        .unwrap_err();
        assert!(erro.to_string().contains("limitando"));
    }

    #[tokio::test]
    async fn recusa_dominio_fora_do_br() {
        let mut saida = Vec::new();
        let op = opcoes("http://127.0.0.1:1".into());
        assert!(
            coletar_dominio(&criar_cliente().unwrap(), &op, "exemplo.com", &mut saida)
                .await
                .is_err()
        );
        assert!(
            coletar_dominio(&criar_cliente().unwrap(), &op, "a.br&x=1", &mut saida)
                .await
                .is_err()
        );
    }
}
