use std::borrow::Cow;
use std::sync::LazyLock;

use regex::Regex;

use crate::target::IMAGE_EXTENSIONS;

const NEWEST_VERSION: &str = "latest";
const SIGN_THAT_KEEPS_NUMBERS_APART: &str = "+";

static MARK: LazyLock<Regex> = LazyLock::new(|| {
    let density = "[0-9](?:[.][0-9]{1,2})?x";
    let hash = r"(?:-[\w-]+)?(?:[.][\w-]*[0-9][\w-]*)?";
    let extensions = format!("(?:[.](?:{}))+", IMAGE_EXTENSIONS.join("|"));
    let encoded_separator = "%(?:[01]|2[0-46-9abcf]|3[b-f]|[57][b-d])";
    Regex::new(&format!(
        r"(?i)(?:@|%40)(?:{density}(?<file_ending>{hash}{extensions})|{NEWEST_VERSION})(?<next>[^\w.:%-]|{encoded_separator}|$)"
    ))
    .unwrap()
});

pub fn without_marks(text: &str) -> Cow<'_, str> {
    MARK.replace_all(
        text,
        format!("{SIGN_THAT_KEEPS_NUMBERS_APART}$file_ending$next"),
    )
}

pub fn ends_with_a_mark(text: &str) -> bool {
    MARK.find(text).is_some_and(|mark| mark.end() == text.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_mark_leaves_and_the_rest_of_the_name_stays() {
        for (text, expected) in [
            ("/logo@2x.png", "/logo+.png"),
            ("/logo%402x.png", "/logo+.png"),
            ("/logo@1.5x.JPG?v=1", "/logo+.JPG?v=1"),
            ("/logo@2x.4f3a2b1c.svg", "/logo+.4f3a2b1c.svg"),
            ("/logo@2x-dark.4f3a2b1c.svg", "/logo+-dark.4f3a2b1c.svg"),
            ("/logo@2x.png.webp", "/logo+.png.webp"),
            ("a@2x.png,b@3x.png", "a+.png,b+.png"),
            ("a%402x.png%2Cb%402x.png%3Fv%3D1", "a+.png%2Cb+.png%3Fv%3D1"),
            ("/ana@l.br-logo@2x.png/b", "/ana@l.br-logo+.png/b"),
            ("/npm/swiper@latest/swiper.js", "/npm/swiper+/swiper.js"),
            ("/npm/a@latest,npm/b@latest", "/npm/a+,npm/b+"),
        ] {
            assert_eq!(without_marks(text), expected);
        }
    }

    #[test]
    fn a_host_that_only_starts_like_a_mark_stays() {
        for text in [
            "ana@2x.com",
            "ana@2x.com.png",
            "ana@2x.com.br.png",
            "ana@2x.png.com",
            "ana@2x.png-loja.com",
            "ana@2x.pngs",
            "ana@2x.png:Abc123",
            "ana%402x.png%3AAbc123",
            "ana@2x.png%253AAbc123",
            "ana@2x.png%2Ecom",
            "ana@5x.digital.png",
            "ana@5x-lojas.digital.png",
            "ana@10x.png",
            "ana@123x.png",
            "ana@x.png",
            "ana@loja2x.png",
            "ana@2x",
            "ana@latest.exemplo",
            "ana@latest-loja",
            "ana@latest:Abc123",
            "ana@latestão",
            "ana@latest%C3%A3o",
            "ana@next",
        ] {
            assert_eq!(without_marks(text), text);
            assert!(!ends_with_a_mark(text), "{text}");
        }
    }

    #[test]
    fn only_a_mark_at_the_end_counts() {
        assert!(ends_with_a_mark("logo@2x.png"));
        assert!(ends_with_a_mark("swiper@latest"));
        assert!(!ends_with_a_mark("swiper@latest/swiper.js"));
        assert!(!ends_with_a_mark("logo.png"));
    }
}
