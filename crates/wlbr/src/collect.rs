use std::io::Write;
use std::time::Duration;

use anyhow::{Context, Result, bail};
use reqwest::{Client, StatusCode};
use url::Url;

use crate::pii::contains_personal_data;
use crate::record::Record;
use crate::url_terms::extract_names;

pub const DEFAULT_CDX_URL: &str = "https://web.archive.org/cdx/search/cdx";
pub const USER_AGENT: &str = concat!(
    "wlbr/",
    env!("CARGO_PKG_VERSION"),
    " (pesquisa de vocabulario agregado; https://github.com/murilobarbosa2002/wordlists-pt-br)"
);

#[derive(Debug, Clone)]
pub struct Options {
    pub base_url: String,
    pub pause: Duration,
    pub max_pages: u32,
    pub max_attempts: u32,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Summary {
    pub urls: usize,
    pub dropped_for_personal_data: usize,
    pub terms: usize,
}

impl Summary {
    pub fn add(&mut self, other: Summary) {
        self.urls += other.urls;
        self.dropped_for_personal_data += other.dropped_for_personal_data;
        self.terms += other.terms;
    }
}

pub fn create_client() -> Result<Client> {
    Client::builder()
        .user_agent(USER_AGENT)
        .timeout(Duration::from_secs(60))
        .build()
        .context("criando cliente HTTP")
}

fn is_allowed_domain(domain: &str) -> bool {
    domain.len() > 3
        && domain
            .rsplit('.')
            .next()
            .is_some_and(|suffix| suffix.eq_ignore_ascii_case("br"))
        && domain
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || matches!(character, '.' | '-'))
}

async fn fetch_page(client: &Client, options: &Options, domain: &str, page: u32) -> Result<String> {
    let page = page.to_string();
    let url = Url::parse_with_params(
        &options.base_url,
        &[
            ("url", domain),
            ("matchType", "domain"),
            ("fl", "original"),
            ("collapse", "urlkey"),
            ("filter", "statuscode:200"),
            ("output", "txt"),
            ("page", page.as_str()),
        ],
    )
    .context("montando a URL do CDX")?;

    for attempt in 0..options.max_attempts {
        let response = client
            .get(url.clone())
            .send()
            .await
            .context("requisição ao CDX")?;
        let status = response.status();
        if status == StatusCode::TOO_MANY_REQUESTS || status == StatusCode::SERVICE_UNAVAILABLE {
            let requested_wait = response
                .headers()
                .get("retry-after")
                .and_then(|value| value.to_str().ok())
                .and_then(|value| value.parse::<u64>().ok())
                .map(Duration::from_secs);
            let wait = requested_wait.unwrap_or_else(|| {
                options
                    .pause
                    .saturating_mul(2u32.saturating_pow(attempt + 1))
            });
            eprintln!(
                "aviso: CDX respondeu {status}; aguardando {wait:?} (tentativa {}/{})",
                attempt + 1,
                options.max_attempts
            );
            tokio::time::sleep(wait).await;
            continue;
        }
        if !status.is_success() {
            bail!("CDX respondeu {status} para {domain} (página {page})");
        }
        return response.text().await.context("lendo a resposta do CDX");
    }
    bail!(
        "CDX segue limitando as requisições para {domain}; abortando para não pressionar o servidor"
    )
}

pub fn write_names_from_urls(domain: &str, urls: &str, output: &mut impl Write) -> Result<Summary> {
    let mut summary = Summary::default();
    for url in urls.lines().map(str::trim).filter(|line| !line.is_empty()) {
        summary.urls += 1;
        if contains_personal_data(url) {
            summary.dropped_for_personal_data += 1;
            continue;
        }
        for (kind, term) in extract_names(url) {
            let record = Record {
                domain: domain.to_owned(),
                kind,
                term,
            };
            writeln!(output, "{}", record.to_line())?;
            summary.terms += 1;
        }
    }
    Ok(summary)
}

pub async fn collect_domain(
    client: &Client,
    options: &Options,
    domain: &str,
    output: &mut impl Write,
) -> Result<Summary> {
    if !is_allowed_domain(domain) {
        bail!("domínio recusado (só domínios .br com letras, números, ponto e hífen): {domain}");
    }
    let mut total = Summary::default();
    for page in 0..options.max_pages {
        if page > 0 {
            tokio::time::sleep(options.pause).await;
        }
        let urls = fetch_page(client, options, domain, page).await?;
        if urls.trim().is_empty() {
            break;
        }
        total.add(write_names_from_urls(domain, &urls, output)?);
    }
    Ok(total)
}

#[cfg(test)]
mod tests {
    use wiremock::matchers::{method, query_param};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    use super::*;

    fn options_for(base_url: String) -> Options {
        Options {
            base_url,
            pause: Duration::from_millis(1),
            max_pages: 5,
            max_attempts: 3,
        }
    }

    #[test]
    fn drops_personal_data_before_writing() {
        let urls = "http://x.gov.br/painel/relatorios?pagina=2\nhttp://x.gov.br/cliente/529.982.247-25\nhttp://x.gov.br/c?e=a%40b.com.br\n";
        let mut output = Vec::new();
        let summary = write_names_from_urls("x.gov.br", urls, &mut output).unwrap();
        let text = String::from_utf8(output).unwrap();
        assert_eq!(summary.urls, 3);
        assert_eq!(summary.dropped_for_personal_data, 2);
        assert_eq!(
            text,
            "x.gov.br\tpath\tpainel\nx.gov.br\tpath\trelatorios\nx.gov.br\tparameter\tpagina\n"
        );
        assert!(!text.contains("529"), "o CPF não pode chegar à saída");
    }

    #[tokio::test]
    async fn reads_pages_until_an_empty_response() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(query_param("page", "0"))
            .respond_with(ResponseTemplate::new(200).set_body_string("http://x.gov.br/painel\n"))
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(query_param("page", "1"))
            .respond_with(ResponseTemplate::new(200).set_body_string("http://x.gov.br/admin\n"))
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(query_param("page", "2"))
            .respond_with(ResponseTemplate::new(200).set_body_string(""))
            .mount(&server)
            .await;

        let mut output = Vec::new();
        let summary = collect_domain(
            &create_client().unwrap(),
            &options_for(server.uri()),
            "x.gov.br",
            &mut output,
        )
        .await
        .unwrap();
        assert_eq!(summary.urls, 2);
        assert_eq!(
            String::from_utf8(output).unwrap(),
            "x.gov.br\tpath\tpainel\nx.gov.br\tpath\tadmin\n"
        );
    }

    #[tokio::test]
    async fn waits_and_retries_after_429() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(query_param("page", "0"))
            .respond_with(ResponseTemplate::new(429).insert_header("retry-after", "0"))
            .up_to_n_times(1)
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(query_param("page", "0"))
            .respond_with(ResponseTemplate::new(200).set_body_string("http://x.gov.br/painel\n"))
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(query_param("page", "1"))
            .respond_with(ResponseTemplate::new(200).set_body_string(""))
            .mount(&server)
            .await;

        let mut output = Vec::new();
        let summary = collect_domain(
            &create_client().unwrap(),
            &options_for(server.uri()),
            "x.gov.br",
            &mut output,
        )
        .await
        .unwrap();
        assert_eq!(summary.urls, 1);
    }

    #[tokio::test]
    async fn gives_up_when_the_server_keeps_limiting() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .respond_with(ResponseTemplate::new(429).insert_header("retry-after", "0"))
            .mount(&server)
            .await;
        let mut output = Vec::new();
        let error = collect_domain(
            &create_client().unwrap(),
            &options_for(server.uri()),
            "x.gov.br",
            &mut output,
        )
        .await
        .unwrap_err();
        assert!(error.to_string().contains("limitando"));
    }

    #[tokio::test]
    async fn refuses_a_domain_outside_br() {
        let mut output = Vec::new();
        let options = options_for("http://127.0.0.1:1".into());
        assert!(
            collect_domain(
                &create_client().unwrap(),
                &options,
                "exemplo.com",
                &mut output
            )
            .await
            .is_err()
        );
        assert!(
            collect_domain(&create_client().unwrap(), &options, "a.br&x=1", &mut output)
                .await
                .is_err()
        );
    }
}
