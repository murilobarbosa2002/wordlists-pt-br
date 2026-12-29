use std::net::Ipv4Addr;
use std::sync::LazyLock;

use regex::Regex;

use crate::target::credentials::SCHEME_END;
use crate::target::grep::is_a_data_file;
use crate::target::secrets::{Certainty, Secret, SecretKind};
use crate::url_terms::URL_START;

const FILE: &str = r"(?:[A-Za-z]:|[^\s:@/]+:[0-9]+/)?[^\s:@]*\.[^\s:@/]+";
const LONGEST_LINE_NUMBER: usize = 8;
const SHORTEST_DOCUMENT: usize = LONGEST_LINE_NUMBER + 1;
const LONGEST_COMMON_LINE_NUMBER: usize = 4;
const LONGEST_COMMON_COLUMN: usize = 2;
const NEVER_IN_A_LONE_PASSWORD: &str = ":=<>{}";
const SIGNS_OF_CODE: &str = "();\"'";

static DOCUMENT_BEFORE_A_TEXT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(&format!(
        r"^{FILE}(?::[0-9]+)?:[0-9]{{{SHORTEST_DOCUMENT},}}:\s*(\S.*?)\s*$"
    ))
    .unwrap()
});
static SHORT_NUMBER_BEFORE_A_TEXT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(&format!(
        r"^(?:{FILE}:)??({FILE}):([0-9]{{1,{LONGEST_LINE_NUMBER}}})(?::([0-9]{{1,{LONGEST_LINE_NUMBER}}}))?: ?(\S.*?)\s*$"
    ))
    .unwrap()
});
static PASSWORD_AFTER_A_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(&format!(
        r"(?i)^(?:{URL_START}[^\s/:]+|[^\s/:]+\.[^\s/:]+)(?::[0-9]+)?/[^\s:?#]*:(\S.*)$"
    ))
    .unwrap()
});
static ROUTE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(?:(?:[\w-]+/)*v[0-9]+(?:/[\w.-]*)*|[a-z][a-z0-9_-]*(?:/[\w.-]+){2,}/?)$")
        .unwrap()
});

pub fn password_of_a_numeric_user(line: &str, text: &str) -> Option<Secret> {
    let (password, certainty) = password_after_a_document(line)
        .map(|password| (password, Certainty::Sure))
        .or_else(|| password_after_a_short_number(line))?;
    Some(Secret {
        range: text.trim_end().strip_suffix(password).map_or(0, str::len)..text.len(),
        kind: match certainty {
            Certainty::Sure => SecretKind::Password,
            Certainty::OnlyIfANameLeaves => SecretKind::LooksLikeACredential,
        },
        certainty,
    })
}

fn password_after_a_document(line: &str) -> Option<&str> {
    let text = DOCUMENT_BEFORE_A_TEXT.captures(line)?.get(1)?.as_str();
    let password = if text.contains(SCHEME_END) {
        password_after_a_url(text)?
    } else {
        text
    };
    password.contains(char::is_alphanumeric).then_some(password)
}

fn password_after_a_short_number(line: &str) -> Option<(&str, Certainty)> {
    let groups = SHORT_NUMBER_BEFORE_A_TEXT.captures(line)?;
    let (file, number) = (groups.get(1)?.as_str(), groups.get(2)?.as_str());
    let (column, word) = (groups.get(3), groups.get(4)?.as_str());
    if let Some(password) = password_after_a_url(word) {
        let word = password.split_whitespace().next()?;
        return is_a_password_and_not_code(word)
            .then_some((password, Certainty::OnlyIfANameLeaves));
    }
    let can_be_a_user = match column {
        Some(column) => is_not_a_common_column(column.as_str(), word),
        None => is_not_a_common_line(file, number, word),
    };
    let is_sure = column.is_none()
        && is_in_a_site(file)
        && number.len() > LONGEST_COMMON_LINE_NUMBER
        && looks_like_a_password(word);
    let certainty = if is_sure {
        Certainty::Sure
    } else {
        Certainty::OnlyIfANameLeaves
    };
    (can_be_a_user && is_a_lone_word(word) && !is_a_path(word)).then_some((word, certainty))
}

pub fn password_after_a_url(text: &str) -> Option<&str> {
    let groups = PASSWORD_AFTER_A_URL.captures(text)?;
    Some(groups.get(1)?.as_str())
}

pub fn is_a_password_and_not_code(word: &str) -> bool {
    is_a_lone_word(word) && !is_a_path(word) && looks_like_a_password(word)
}

pub fn is_a_short_number(user: &str) -> bool {
    user.len() <= LONGEST_LINE_NUMBER && user.bytes().all(|byte| byte.is_ascii_digit())
}

fn is_not_a_common_line(file: &str, number: &str, word: &str) -> bool {
    let is_a_common_number = number.len() <= LONGEST_COMMON_LINE_NUMBER;
    let can_be_a_user = match (is_in_a_site(file), is_a_common_number) {
        (true, false) => true,
        (false, true) => false,
        (true, true) | (false, false) => looks_like_a_password(word),
    };
    can_be_a_user && !is_a_data_file(file)
}

fn is_not_a_common_column(number: &str, word: &str) -> bool {
    number.len() > LONGEST_COMMON_COLUMN
        && (number.len() > LONGEST_COMMON_LINE_NUMBER || looks_like_a_password(word))
}

fn is_in_a_site(file: &str) -> bool {
    let address = file.trim_start_matches('/');
    let site = address
        .split_once('/')
        .and_then(|(site, _)| site.split(':').next())
        .unwrap_or_default();
    let is_a_domain = site.rsplit_once('.').is_some_and(|(name, top_level)| {
        !name.is_empty() && top_level.len() > 1 && top_level.chars().all(char::is_alphabetic)
    });
    is_a_domain || site.parse::<Ipv4Addr>().is_ok()
}

fn is_a_lone_word(text: &str) -> bool {
    text.contains(char::is_alphanumeric)
        && !text.contains(char::is_whitespace)
        && !text.contains(|character: char| NEVER_IN_A_LONE_PASSWORD.contains(character))
}

fn is_a_path(text: &str) -> bool {
    text.starts_with('/') || ROUTE.is_match(text)
}

fn looks_like_a_password(text: &str) -> bool {
    text.contains(|character: char| character.is_ascii_digit())
        && !text.contains(|character: char| SIGNS_OF_CODE.contains(character))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn found(line: &str) -> Option<(&str, Certainty)> {
        password_of_a_numeric_user(line, line)
            .map(|secret| (line[secret.range].trim_end(), secret.certainty))
    }

    #[test]
    fn a_number_as_long_as_a_document_is_always_a_user() {
        for (line, expected) in [
            ("a.php:123456789:Abc", Some("Abc")),
            ("a.txt:12:123456789:Abc", Some("Abc")),
            ("a.txt:12:123456789:/Abc", Some("/Abc")),
            ("a.txt:123456789: Abc \t", Some("Abc")),
            ("a.txt:123456789:Abc d", Some("Abc d")),
            ("a.txt:123456789:Abc/d==", Some("Abc/d==")),
            ("a.txt:123456789:Abc:{d}", Some("Abc:{d}")),
            ("a.txt:123456789:api/v1", Some("api/v1")),
            ("a.txt:123456789:https://l.br/a:Abc", Some("Abc")),
            ("a.txt:123456789:https://l.br/:Abc", Some("Abc")),
            ("a.txt:123456789:https://l.br/a/b:Abc/d", Some("Abc/d")),
            ("a.txt:123456789:https://l.br/a:Abc | d", Some("Abc | d")),
            ("a.txt:123456789:l.br/a:Abc", Some("l.br/a:Abc")),
            ("a.txt:123456789:https://l.br/a", None),
            ("a.txt:123456789:Abc:https://l.br/a", None),
            ("a.txt:123456789:--", None),
        ] {
            let expected = expected.map(|word| (word, Certainty::Sure));
            assert_eq!(found(line), expected, "{line}");
        }
    }

    #[test]
    fn a_short_number_is_a_user_by_the_file_and_the_word() {
        let (sure, only_if) = (Certainty::Sure, Certainty::OnlyIfANameLeaves);
        for (line, expected) in [
            ("web/a.php:1234:Abc1", None),
            ("web/a.php:12345:Abc", None),
            ("web/a.php:12345:Abc1", Some(("Abc1", only_if))),
            ("web/a.php:12345678:Abc1", Some(("Abc1", only_if))),
            ("a.php:12345:Abc1", Some(("Abc1", only_if))),
            ("/a.php:12345:Abc1", Some(("Abc1", only_if))),
            ("C:/web/a.php:12345:Abc1", Some(("Abc1", only_if))),
            ("l.br/a.php:1234:Abc", None),
            ("l.br/a.php:1234:Abc1", Some(("Abc1", only_if))),
            ("l.br/a.php:12345:Abc", Some(("Abc", only_if))),
            ("l.br/a.php:12345:Abc1", Some(("Abc1", sure))),
            ("l.br/a.php:12345:Abc1 \t", Some(("Abc1", sure))),
            ("l.br:80/a.php:12345:Abc1", Some(("Abc1", sure))),
            ("//l.br/a.php:12345:Abc1", Some(("Abc1", sure))),
            ("10.0.0.5/a.php:12345:Abc1", Some(("Abc1", sure))),
            ("10.0.0/a.php:12345:Abc", None),
            ("a.d/b.conf:12345:Abc", None),
            ("v1.23/a.php:12345:Abc", None),
            (".git/a.php:12345:Abc", None),
            ("./l.br/a.php:12345:Abc", None),
            ("l.br/a.TXT:12345:Abc1", None),
            ("l.br/a:12345:Abc1", None),
            ("a.txt:12345:https://l.br/a:Abc", None),
            ("a.txt:12345:https://l.br/a:Abc1", Some(("Abc1", only_if))),
            ("a.txt:12:https://l.br:80/a:Abc1", Some(("Abc1", only_if))),
            (
                "a.txt:12:12345:https://l.br/a:Abc1",
                Some(("Abc1", only_if)),
            ),
            ("a.txt:12:12345:l.br/a:Abc1", Some(("Abc1", only_if))),
            ("a.txt:12:12345:l.br:80/a:Abc1", Some(("Abc1", only_if))),
            ("a.txt:12:l.br/a:Abc1 | d", Some(("Abc1 | d", only_if))),
            ("a.txt:12:l.br/a:Abc | d1", None),
            ("a.txt:12:12345:l/a:Abc1", None),
            ("l.br/a.php:12345: Abc1", Some(("Abc1", sure))),
            ("l.br/a.php:12345:  Abc1", None),
            ("a.sql:l.br/a.php:12345:Abc1", Some(("Abc1", sure))),
            ("a.sql:l.br/a.php:1234:Abc", None),
            ("l.br/a.php:12345:Abc1 d", None),
            ("a.txt:12:https://l.br/a:api/v1", None),
            ("a.txt:12:https://l.br/a?b=1:2", None),
            ("a.txt:12:https://l.br/a#b:2", None),
            ("a.txt:12:https://l.br/a:b1?c=1", None),
            ("l.br/a.php:12:https://l.br:80/a", None),
        ] {
            assert_eq!(found(line), expected, "{line}");
        }
    }

    #[test]
    fn a_wide_column_can_be_a_user() {
        for (line, expected) in [
            ("a.txt:1:12:Abc1", false),
            ("a.txt:1:123:Abc1", true),
            ("a.txt:1:1234:Abc", false),
            ("a.txt:1:1234:Abc1", true),
            ("a.txt:1:12345:Abc", true),
            ("l.br/a.js:12345:678:Abc1", true),
            ("a.log.1:12345:10.0.0.5 - - \"GET /a1\"", false),
        ] {
            let certainty = expected.then_some(Certainty::OnlyIfANameLeaves);
            assert_eq!(found(line).map(|found| found.1), certainty, "{line}");
        }
    }

    #[test]
    fn only_a_lone_word_can_be_the_password() {
        for word in [
            "/abc",
            "a Abc",
            "a:Abc",
            "a=Abc",
            "<a",
            "a>",
            "a{",
            "a}",
            ");",
            "api/v1",
            "v1/abc",
            "Api/v1/abc/",
            "abc/def/Ghi.do",
            "abc/def/ghi/",
        ] {
            assert_eq!(found(&format!("l.br/a.php:12345:{word}")), None, "{word}");
        }
        for word in [
            "Abc;1",
            "Abc(1",
            "Abc/1",
            "abc/v1x",
            "Abc/def/ghi",
            "abc/def/g@",
        ] {
            assert!(
                found(&format!("l.br/a.php:12345:{word}")).is_some(),
                "{word}"
            );
        }
        for word in ["Abc1;", "Abc(1", "Abc1)", "'Abc1", "\"Abc1"] {
            assert_eq!(found(&format!("l.br/a.php:1234:{word}")), None, "{word}");
        }
    }
}
