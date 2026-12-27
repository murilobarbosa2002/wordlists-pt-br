use url::Url;

use crate::url_terms::{has_scheme, parse_url};

const PLACEHOLDER_HOST: &str = "host.invalid";

pub fn find_url(line: &str) -> Option<Url> {
    let line = line.replace("&amp;", "&");
    let words: Vec<&str> = line.split_whitespace().collect();
    let text = if let [only_word] = words[..] {
        only_word
    } else {
        words
            .into_iter()
            .find(|word| word.contains("://") || word.starts_with('/'))?
    };
    let first_part = text.split(['/', '?']).next().unwrap_or_default();
    if first_part.contains(['<', ',', '"']) {
        return None;
    }
    if has_scheme(text) || text.starts_with("//") || first_part.contains(['.', ':']) {
        parse_url(text)
    } else {
        parse_url(&format!(
            "{PLACEHOLDER_HOST}/{}",
            text.trim_start_matches('/')
        ))
    }
}
