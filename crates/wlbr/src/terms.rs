#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TermKind {
    Path,
    Parameter,
}

#[must_use]
pub fn to_file_content(terms: &[String]) -> String {
    if terms.is_empty() {
        return String::new();
    }
    let mut content = terms.join("\n");
    content.push('\n');
    content
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_terms_make_an_empty_file() {
        assert_eq!(to_file_content(&[]), "");
        assert_eq!(to_file_content(&["a".into(), "b".into()]), "a\nb\n");
    }
}
