use std::net::Ipv4Addr;
use std::sync::LazyLock;

use regex::Regex;

use crate::target::credentials::WORD_SEPARATORS;
use crate::target::secrets::{Certainty, Secret, SecretKind};
use crate::target::urls::starts_with_a_scheme;
use crate::url_terms::URL_START;

const COMPANY: &str = r"[0-9A-Z]{2}\.[0-9A-Z]{3}\.[0-9A-Z]{3}/[0-9A-Z]{4}-[0-9]{2}";
const PHONE: &str =
    r"(?:\+[0-9]{1,3}[ .-]?(?:\(?[0-9]{2}\)?[ .-]?)?|\([0-9]{2}\)[ .-]?)[0-9][0-9.-]*[0-9]";
const ACCOUNT: &str = "[0-9][0-9.]*[/-][0-9./-]*[0-9xX]";
const FEWEST_DIGITS: usize = 5;
pub const START_OF_ANOTHER_ADDRESS: &str = "//";
pub const SIGNS_BEFORE_ANOTHER_URL: &str = ":,;|(]\"'`";

static START_OF_A_NUMBER: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(&format!("^(?:{COMPANY}|{PHONE}|{ACCOUNT})")).unwrap());
static DATE: LazyLock<Regex> = LazyLock::new(|| {
    let (day, separator) = ("[0-9]{1,2}", "[./-]");
    Regex::new(&format!(
        "^(?:[0-9]{{4}}{separator}{day}{separator}{day}|{day}{separator}{day}{separator}(?:[0-9]{{2}}){{1,2}}|20[0-9]{{6}}-[0-9]{{6}})$"
    ))
    .unwrap()
});
static HOUR_AND_MINUTE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new("[0-9]{2}:[0-9]{2}:$").unwrap());
static USER_AFTER_AN_ADDRESS: LazyLock<Regex> = LazyLock::new(|| {
    let separators = regex::escape(WORD_SEPARATORS);
    Regex::new(&format!(
        r"/[^\s{separators}]*?:({COMPANY}|{PHONE}|{ACCOUNT}):"
    ))
    .unwrap()
});
static USER_BEFORE_AN_ADDRESS: LazyLock<Regex> = LazyLock::new(|| {
    let separators = regex::escape(WORD_SEPARATORS);
    Regex::new(&format!(
        r"(?:^|[\s{separators}:])({COMPANY}|{PHONE}|{ACCOUNT}):(?:[^\s:/{separators}]+(?::[0-9]+)?)?/[^\s:?\#{separators}]*:"
    ))
    .unwrap()
});
static END_OF_A_PASSWORD: LazyLock<Regex> = LazyLock::new(|| {
    let signs = regex::escape(SIGNS_BEFORE_ANOTHER_URL);
    Regex::new(&format!(r#"(?i)[\s"<>`\\]|[{signs}]+{URL_START}"#)).unwrap()
});

pub fn passwords_of_signed_users(text: &str) -> Vec<Secret> {
    let mut secrets = passwords_after(&USER_AFTER_AN_ADDRESS, text);
    secrets.extend(passwords_after(&USER_BEFORE_AN_ADDRESS, text));
    secrets
}

pub fn until_the_end_of_a_password(text: &str) -> &str {
    &text[..END_OF_A_PASSWORD
        .find(text)
        .map_or(text.len(), |end| end.start())]
}

pub fn signed_user_before(separators: [char; 2], text: &str) -> Option<&str> {
    let user = &text[..length_of_the_number(text)];
    (is_a_signed_user(user) && text[user.len()..].starts_with(separators)).then_some(user)
}

pub fn is_a_signed_user(text: &str) -> bool {
    let digits = text.bytes().filter(u8::is_ascii_digit).count();
    let address = text.split('/').next().unwrap_or_default();
    length_of_the_number(text) == text.len()
        && digits >= FEWEST_DIGITS
        && !DATE.is_match(text)
        && address.parse::<Ipv4Addr>().is_err()
}

fn passwords_after(user: &Regex, text: &str) -> Vec<Secret> {
    let mut secrets = Vec::new();
    let mut position = 0;
    while let Some(groups) = user.captures_at(text, position) {
        let start = groups.get_match().end();
        position = start - 1;
        let rest = &text[start..];
        let is_an_address =
            rest.starts_with(START_OF_ANOTHER_ADDRESS) || starts_with_a_scheme(rest);
        let is_after_a_time = groups
            .get(1)
            .is_some_and(|number| HOUR_AND_MINUTE.is_match(&text[..number.start()]));
        if is_an_address || is_after_a_time || !is_a_signed_user(&groups[1]) {
            continue;
        }
        let password = until_the_end_of_a_password(rest);
        if password.contains(char::is_alphanumeric) {
            position = start + password.len();
            secrets.push(Secret {
                range: start..position,
                kind: SecretKind::Password,
                certainty: Certainty::Sure,
            });
        }
    }
    secrets
}

fn length_of_the_number(text: &str) -> usize {
    START_OF_A_NUMBER
        .find(text)
        .map_or(0, |number| number.end())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_number_with_signs_can_be_a_user() {
        for user in [
            "11.222.333/0001-81",
            "529.982.247-25",
            "12.345.678-9",
            "12.345.678-X",
            "1234/56789-0",
            "1234-5",
            "+5511987654321",
            "+55 (11) 98765-4321",
            "(11)98765-4321",
            "(11) 98765-4321",
            "+55-11-98765-4321",
            "+55-(11)-98765-4321",
            "(11)-98765-4321",
            "12.ABC.345/01DE-35",
        ] {
            assert!(is_a_signed_user(user), "{user}");
            assert_eq!(
                signed_user_before([';', ':'], &format!("{user};a")),
                Some(user)
            );
            assert_eq!(signed_user_before([';', ':'], &format!("{user}b;a")), None);
        }
        for text in [
            "",
            "12345",
            "123-4",
            "10.10.100.100",
            "2026-12-29",
            "2026/12/29",
            "29.12.2026",
            "29/12/2026",
            "5/1/2026",
            "2026-1-5",
            "29/12/26",
            "10.10.100.0/24",
            "20261229-102030",
            "12.345.678",
            "1.12.2610",
            "30.123456",
            "1234-5a",
            "a1234-5",
            "1234 5678",
        ] {
            assert!(!is_a_signed_user(text), "{text}");
            assert_eq!(signed_user_before([';', ':'], &format!("{text};a")), None);
        }
    }

    #[test]
    fn the_password_comes_after_the_address_and_the_number() {
        for (line, expected) in [
            ("https://l.br/a:1234-5:Abc/d", Some("Abc/d")),
            ("https://l.br:1234-5:Abc e", Some("Abc")),
            ("https://l.br:80/a/b.php:1234-5:Abc", Some("Abc")),
            ("http://intranet/a:1234-5:Abc", Some("Abc")),
            ("l.br/a:1234-5:Abc", Some("Abc")),
            ("intranet/a:1234-5:Abc", Some("Abc")),
            ("/a:1234-5:Abc", Some("Abc")),
            ("a:12:https://l.br/a:1234-5:Abc", Some("Abc")),
            ("l.br/a:1234-5:Abc,https://l.br/b", Some("Abc")),
            ("1234-5:l.br/a:Abc", Some("Abc")),
            ("1234-5:l.br:80/a:Abc", Some("Abc")),
            ("a \"1234-5:intranet/a:Abc\"", Some("Abc")),
            ("1;1234-5:/a:Abc", Some("Abc")),
            ("a1234-5:l.br/a:Abc", None),
            ("1234-5:l.br/a", None),
            ("1234-5:Abc", None),
            ("a/b:1234-5: Abc", None),
            ("a:1234-5:Abc", None),
            ("a/b,c:1234-5:Abc", None),
            ("a/b:10:20:30.123:Abc", None),
            ("a/b:10:20:30.123-03:00", None),
            ("a/b:10:20:1234-5:Abc", None),
            ("a/b:1:20:1234-5:Abc", Some("Abc")),
            ("1234-5:/a,https://l.br/b", None),
            ("1234-5:/a,b:Abc", None),
            ("a/b:1234-5://l.br/b", None),
            ("a/b:1234-5:https://l.br/a", None),
            ("https://l.br/a:12345:Abc", None),
            ("https://l.br/a:2026-12-29:Abc", None),
            ("https://l.br/a:10.10.100.100:Abc", None),
            ("https://l.br/a?b=1:1234-5:Abc", Some("Abc")),
            ("https://l.br/a:1234-5", None),
        ] {
            let secrets = passwords_of_signed_users(line);
            let found = secrets.first().map(|secret| &line[secret.range.clone()]);
            assert_eq!(found, expected, "{line}");
        }
    }
}
