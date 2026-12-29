use std::sync::LazyLock;

use regex::Regex;

const DATA_EXTENSIONS: &str = "csv|env|jsonl|log|lst|md|out|tsv|txt";
const CODE_EXTENSIONS: &str = "conf|htm|html|ini|js|json|php|properties|py|sql|ts|xml|yaml|yml";

static FILE_AND_LINE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(&format!(
        r"(?i)^(?:[a-z]:)?[^\s:@]*\.(?:(?:{DATA_EXTENSIONS})(?::\d+){{0,2}}|(?:{CODE_EXTENSIONS})(?::\d+){{1,2}}):"
    ))
    .unwrap()
});
static FILE_NAME: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(&format!(
        r"(?i)^[^@]*\.(?:{DATA_EXTENSIONS}|{CODE_EXTENSIONS})$"
    ))
    .unwrap()
});

static DATA_FILE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(&format!(r"(?i)\.(?:{DATA_EXTENSIONS})$")).unwrap());

pub fn text_after_the_file(line: &str) -> &str {
    FILE_AND_LINE
        .find(line)
        .map_or(line, |prefix| &line[prefix.end()..])
}

pub fn line_found_by_grep(line: &str) -> &str {
    let found = text_after_the_file(line);
    if found.trim().bytes().all(|byte| byte.is_ascii_digit()) {
        line
    } else {
        found
    }
}

pub fn is_a_data_file(file: &str) -> bool {
    DATA_FILE.is_match(file)
}

pub fn is_a_file(text: &str) -> bool {
    text.contains('/') || FILE_NAME.is_match(text)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_file_and_the_line_number_leave() {
        for (line, expected) in [
            ("urls.txt:/painel", "/painel"),
            ("urls.txt:12:/painel", "/painel"),
            ("urls.txt:12:5:/painel", "/painel"),
            ("recon/.env:3:DB_PASSWORD=Abc", "DB_PASSWORD=Abc"),
            ("/home/ana/recon/gau.TXT:123456:/painel", "/painel"),
            ("C:/recon/urls.txt:/painel", "/painel"),
            ("C:\\recon\\urls.txt:12:/painel", "/painel"),
            ("web/config.php:12:$senha = 1", "$senha = 1"),
            ("web/app.js:12:5:var x", "var x"),
        ] {
            assert_eq!(line_found_by_grep(line), expected, "{line}");
        }
    }

    #[test]
    fn a_line_that_did_not_come_from_grep_stays_whole() {
        for line in [
            "/painel: 200",
            "/arquivo.txt:200",
            "/arquivo.txt:",
            "loja.exemplo/entrar.php:maria:Abc123",
            "maria@loja.md:Abc123:/painel",
            "maria:Abc.txt:1",
            "https://loja.exemplo/a.txt:maria:Abc123",
            "recon/urls:12:/painel",
            "o arquivo urls.txt:12:/painel",
            "",
        ] {
            assert_eq!(line_found_by_grep(line), line, "{line}");
        }
    }

    #[test]
    fn a_path_and_a_known_extension_are_a_file() {
        for text in ["recon/urls", "urls.txt", "config.PHP", ".env"] {
            assert!(is_a_file(text), "{text}");
        }
        for text in [
            "urls",
            "maria.silva",
            "maria@loja.md",
            "10.0.0.5",
            "LOJA\\maria",
            "",
        ] {
            assert!(!is_a_file(text), "{text}");
        }
    }
}
