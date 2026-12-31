use std::sync::LazyLock;

use regex::{Captures, Regex};

const DATA_EXTENSIONS: &str = "csv|env|jsonl|log|lst|md|out|tsv|txt";
const CONFIG_EXTENSIONS: &str = "cfg|cnf|conf|env|ini|properties|tfvars|toml|ya?ml";
const ANY_PATH: &str = r"(?:[A-Za-z]:)?[^\s:=@]+";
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

static CONFIG_FILE: LazyLock<Regex> = LazyLock::new(|| {
    let copy = "bak|dist|example|local|old|orig|sample|save";
    Regex::new(&format!(
        r"(?i)(?:^|[/\\])(?:config\.(?:{copy})|[^/\\]*\.(?:{CONFIG_EXTENSIONS})(?:[.-][^/\\]*)?)$"
    ))
    .unwrap()
});
static FILE_WITHOUT_AN_EXTENSION: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?:^|[/\\])\.?[^./\\]+$").unwrap());
static FILE_KNOWN_BY_ITS_NAME: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?:^|[/\\])(?:credentials|Dockerfile|Jenkinsfile|Makefile|Procfile|Vagrantfile)$")
        .unwrap()
});
static FILE_AND_NUMBERS: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(&format!("^({ANY_PATH})(?::[0-9]+){{1,2}}:")).unwrap());
static FILE_AND_COLON: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(&format!("^({ANY_PATH}):")).unwrap());
static FILE_AND_NUMBER_OF_A_LINE_AROUND: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(&format!("^({ANY_PATH})-[0-9]+-")).unwrap());

static DATA_FILE_OF_A_LINE_AROUND: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(&format!(r"(?i)^\S*?\.(?:{DATA_EXTENSIONS})-(?:[0-9]+-)?")).unwrap()
});
static DATA_FILE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(&format!(r"(?i)\.(?:{DATA_EXTENSIONS})$")).unwrap());

pub fn text_after_the_file(line: &str) -> &str {
    FILE_AND_LINE
        .find(line)
        .map_or(line, |prefix| &line[prefix.end()..])
}

pub fn text_of_a_line_around(line: &str) -> &str {
    DATA_FILE_OF_A_LINE_AROUND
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

pub fn file_and_text(line: &str) -> Option<(&str, &str)> {
    let in_a_known_file = |groups: &Captures| {
        groups.get(1).is_some_and(|file| {
            CONFIG_FILE.is_match(file.as_str()) || FILE_KNOWN_BY_ITS_NAME.is_match(file.as_str())
        })
    };
    let after_a_revision = line.split_once(':').map_or("", |(_, rest)| rest);
    let (groups, line) = FILE_AND_NUMBERS
        .captures(line)
        .or_else(|| FILE_AND_COLON.captures(line).filter(in_a_known_file))
        .or_else(|| FILE_AND_NUMBER_OF_A_LINE_AROUND.captures(line))
        .map(|groups| (groups, line))
        .or_else(|| {
            [&FILE_AND_NUMBERS, &FILE_AND_COLON]
                .into_iter()
                .find_map(|shape| shape.captures(after_a_revision).filter(in_a_known_file))
                .map(|groups| (groups, after_a_revision))
        })?;
    Some((groups.get(1)?.as_str(), &line[groups.get_match().end()..]))
}

pub fn is_a_config_file(file: &str) -> bool {
    CONFIG_FILE.is_match(file) || FILE_WITHOUT_AN_EXTENSION.is_match(file)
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
    fn the_file_and_the_number_of_a_line_around_leave() {
        for (line, expected) in [
            ("recon/urls.txt-12-painel", "painel"),
            ("recon/urls.txt-painel", "painel"),
            ("recon/urls.txt:12:painel", "recon/urls.txt:12:painel"),
            ("painel-2-novo", "painel-2-novo"),
        ] {
            assert_eq!(text_of_a_line_around(line), expected, "{line}");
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

    #[test]
    fn the_file_is_told_from_the_text_that_grep_found_in_it() {
        for (line, expected) in [
            ("my.cnf:3:senha = a", ("my.cnf", "senha = a")),
            ("my.cnf-3-senha = a", ("my.cnf", "senha = a")),
            ("my.cnf:3:1:senha = a", ("my.cnf", "senha = a")),
            (
                "a-2026-12-30/my.cnf:senha = a",
                ("a-2026-12-30/my.cnf", "senha = a"),
            ),
            (
                "a-2026-12-30/my.cnf-3-senha = a",
                ("a-2026-12-30/my.cnf", "senha = a"),
            ),
            ("HEAD~2:my.cnf:3:senha = a", ("my.cnf", "senha = a")),
            ("4f2a9c1:my.cnf:senha = a", ("my.cnf", "senha = a")),
            ("origin/main:my.cnf:3:senha = a", ("my.cnf", "senha = a")),
            ("Makefile:SENHA=a", ("Makefile", "SENHA=a")),
            ("etc/my.cnf:senha = a", ("etc/my.cnf", "senha = a")),
            ("app/.env.local:SENHA=a", ("app/.env.local", "SENHA=a")),
            ("bin/deploy:4:SENHA=a", ("bin/deploy", "SENHA=a")),
            ("main.go:12:senha = a", ("main.go", "senha = a")),
            (
                r"C:\loja\my.cnf:3:senha = a",
                (r"C:\loja\my.cnf", "senha = a"),
            ),
        ] {
            assert_eq!(file_and_text(line), Some(expected), "{line}");
        }
    }

    #[test]
    fn a_line_without_a_file_has_no_text_of_a_file() {
        for line in [
            "senha = a",
            "campo:senha=a",
            "campo:main.go:12:senha=a",
            "main.go:senha = a",
            "loja.exemplo/entrar:senha=a",
            "https://loja.exemplo/a:12:senha=a",
            "ana@loja.exemplo:3:senha=a",
        ] {
            assert_eq!(file_and_text(line), None, "{line}");
        }
    }

    #[test]
    fn a_config_file_is_told_by_its_name() {
        for file in [
            "my.cnf",
            "etc/app.conf",
            "app.conf.bak",
            "app.conf-2026-12-30",
            ".envrc",
            ".env-prod",
            r"C:\loja.antiga\config.old",
            r"C:\loja.antiga\.env-prod",
            r"C:\loja.antiga\Makefile",
            ".env",
            "app/.env.production",
            "config.old",
            "settings.toml",
            "docker-compose.yml",
            "Makefile",
            ".npmrc",
            ".git/config",
        ] {
            assert!(is_a_config_file(file), "{file}");
        }
        for file in [
            "main.go",
            "config.go",
            "src/App.java",
            "main.tf",
            "urls.txt",
            "dump.sql.gz",
        ] {
            assert!(!is_a_config_file(file), "{file}");
        }
    }
}
