const COMMENT_MARK: char = '#';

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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parsing_terms_skips_comments() {
        assert_eq!(parse_terms("# c\n\nboleto\n  pix \n"), ["boleto", "pix"]);
    }
}
