use percent_encoding::percent_decode_str;
use url::Url;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum TermKind {
    Path,
    Parameter,
}

impl TermKind {
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            TermKind::Path => "path",
            TermKind::Parameter => "parameter",
        }
    }

    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "path" => Some(TermKind::Path),
            "parameter" => Some(TermKind::Parameter),
            _ => None,
        }
    }
}

#[must_use]
pub fn decode_utf8_or_latin1(bytes: &[u8]) -> String {
    match std::str::from_utf8(bytes) {
        Ok(text) => text.to_owned(),
        Err(_) => bytes.iter().copied().map(char::from).collect(),
    }
}

#[must_use]
pub fn has_scheme(text: &str) -> bool {
    text.split_once("://")
        .is_some_and(|(before, _)| !before.contains(['/', '?']))
}

#[must_use]
pub fn parse_url(text: &str) -> Option<Url> {
    if has_scheme(text) {
        Url::parse(text).ok()
    } else {
        Url::parse(&format!("http://{text}")).ok()
    }
}

#[must_use]
pub fn extract_names(url: &str) -> Vec<(TermKind, String)> {
    parse_url(url).as_ref().map(names_in).unwrap_or_default()
}

#[must_use]
pub fn names_in(url: &Url) -> Vec<(TermKind, String)> {
    let mut names = Vec::new();
    if let Some(segments) = url.path_segments() {
        for segment in segments.filter(|segment| !segment.is_empty()) {
            names.push((TermKind::Path, decode_name(segment)));
        }
    }
    for pair in url.query().unwrap_or_default().split('&') {
        let name = decode_name(&pair.split('=').next().unwrap_or_default().replace('+', " "));
        if !name.is_empty() {
            names.push((TermKind::Parameter, name));
        }
    }
    names
}

fn decode_name(encoded: &str) -> String {
    let bytes: Vec<u8> = percent_decode_str(encoded).collect();
    decode_utf8_or_latin1(&bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_in_latin_1_is_read_in_the_path_and_in_the_query() {
        assert_eq!(
            extract_names("http://exemplo.com.br/relat%F3rio?situa%E7%E3o=1"),
            [
                (TermKind::Path, "relatório".to_owned()),
                (TermKind::Parameter, "situação".to_owned()),
            ]
        );
    }

    #[test]
    fn a_url_inside_a_parameter_is_not_the_address() {
        assert!(has_scheme("https://exemplo.com.br/a"));
        assert!(!has_scheme("exemplo.com.br/a?url=https://exemplo.com.br"));
        assert!(!has_scheme("/a?url=https://exemplo.com.br"));
    }

    #[test]
    fn extracts_path_and_parameter_names_without_values() {
        assert_eq!(
            extract_names("https://exemplo.gov.br/painel/relatorios?pagina=2&ordem=nome"),
            vec![
                (TermKind::Path, "painel".into()),
                (TermKind::Path, "relatorios".into()),
                (TermKind::Parameter, "pagina".into()),
                (TermKind::Parameter, "ordem".into()),
            ]
        );
    }

    #[test]
    fn decodes_accents() {
        assert_eq!(
            extract_names("http://exemplo.com.br/relat%C3%B3rios"),
            vec![(TermKind::Path, "relatórios".into())]
        );
    }

    #[test]
    fn invalid_url_yields_no_names() {
        assert_eq!(extract_names("http://"), Vec::new());
    }
}
