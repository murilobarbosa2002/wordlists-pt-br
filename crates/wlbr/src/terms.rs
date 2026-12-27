const COMMENT_MARK: char = '#';

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TermKind {
    Path,
    Parameter,
}

#[must_use]
pub fn parse_terms(text: &str) -> Vec<String> {
    text.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !is_comment(line))
        .map(str::to_owned)
        .collect()
}

#[must_use]
pub fn is_comment(line: &str) -> bool {
    line.starts_with(COMMENT_MARK)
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

    #[test]
    fn parsing_terms_skips_comments() {
        assert_eq!(parse_terms("# c\n\nboleto\n  pix \n"), ["boleto", "pix"]);
    }
}
