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
pub fn extract_names(url: &str) -> Vec<(TermKind, String)> {
    let url = if url.contains("://") {
        url.to_owned()
    } else {
        format!("http://{url}")
    };
    let Ok(parsed) = Url::parse(&url) else {
        return Vec::new();
    };
    let mut names = Vec::new();
    if let Some(segments) = parsed.path_segments() {
        for segment in segments.filter(|segment| !segment.is_empty()) {
            names.push((
                TermKind::Path,
                percent_decode_str(segment).decode_utf8_lossy().into_owned(),
            ));
        }
    }
    for (name, _) in parsed.query_pairs() {
        if !name.is_empty() {
            names.push((TermKind::Parameter, name.into_owned()));
        }
    }
    names
}

#[cfg(test)]
mod tests {
    use super::*;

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
