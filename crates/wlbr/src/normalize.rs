use std::sync::LazyLock;

use percent_encoding::percent_decode_str;
use regex::Regex;
use unicode_normalization::UnicodeNormalization;

use crate::config::{Rules, Stoplist};

static DATE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\d{4}-\d{2}-\d{2}|\d{2}-\d{2}-\d{4}").unwrap());
static UUID: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"[0-9a-f]{8}-?[0-9a-f]{4}-?[0-9a-f]{4}-?[0-9a-f]{4}-?[0-9a-f]{12}").unwrap()
});
static LONG_HEX: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^[0-9a-f]{16,}$").unwrap());
static ALLOWED_CHARACTERS: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^[a-z0-9_.\-]+$").unwrap());

#[must_use]
pub fn fold_accents(text: &str) -> String {
    text.nfd()
        .filter(|character| !unicode_normalization::char::is_combining_mark(*character))
        .collect::<String>()
        .to_lowercase()
}

#[must_use]
pub fn normalize_term(raw: &str, rules: &Rules, stoplist: &Stoplist) -> Option<String> {
    let decoded = percent_decode_str(raw).decode_utf8_lossy();
    let term = fold_accents(decoded.trim());

    let length = term.chars().count();
    if length < rules.min_length || length > rules.max_length {
        return None;
    }
    if !ALLOWED_CHARACTERS.is_match(&term) {
        return None;
    }
    if term.chars().filter(char::is_ascii_digit).count() > rules.max_digits {
        return None;
    }
    if DATE.is_match(&term) || UUID.is_match(&term) || LONG_HEX.is_match(&term) {
        return None;
    }
    if term.split('-').filter(|part| !part.is_empty()).count() >= rules.max_slug_words {
        return None;
    }
    if rules.ignored.contains(&term)
        || stoplist.terms.contains(&term)
        || stoplist
            .suffixes
            .iter()
            .any(|suffix| term.ends_with(suffix.as_str()))
    {
        return None;
    }
    Some(term)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::rules_for_tests;

    fn normalize(raw: &str) -> Option<String> {
        normalize_term(
            raw,
            &rules_for_tests(),
            &Stoplist::from_text("janeiro\n.jpg\n"),
        )
    }

    #[test]
    fn removes_accents_and_case() {
        assert_eq!(normalize("Relatórios").as_deref(), Some("relatorios"));
        assert_eq!(normalize("relat%C3%B3rios").as_deref(), Some("relatorios"));
    }

    #[test]
    fn drops_ids_dates_hashes_and_uuids() {
        assert_eq!(normalize("12345"), None);
        assert_eq!(normalize("2024-03-12"), None);
        assert_eq!(normalize("a1b2c3d4e5f60718"), None);
        assert_eq!(normalize("123e4567-e89b-12d3-a456-426614174000"), None);
    }

    #[test]
    fn drops_headline_slugs() {
        assert_eq!(normalize("prefeitura-anuncia-novo-hospital"), None);
        assert_eq!(normalize("nota-fiscal").as_deref(), Some("nota-fiscal"));
    }

    #[test]
    fn applies_stoplist_cms_paths_and_extensions() {
        assert_eq!(normalize("Janeiro"), None);
        assert_eq!(normalize("wp-content"), None);
        assert_eq!(normalize("foto.jpg"), None);
    }

    #[test]
    fn drops_invalid_lengths_and_characters() {
        assert_eq!(normalize("a"), None);
        assert_eq!(normalize("com espaco"), None);
        assert_eq!(normalize(&"a".repeat(31)), None);
    }

    proptest::proptest! {
        #[test]
        fn normalizing_twice_changes_nothing(raw in "\\PC{0,40}") {
            if let Some(once) = normalize(&raw) {
                proptest::prop_assert_eq!(normalize(&once), Some(once));
            }
        }
    }
}
