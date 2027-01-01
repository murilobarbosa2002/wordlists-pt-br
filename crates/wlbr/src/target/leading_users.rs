use std::sync::LazyLock;

use regex::Regex;

use crate::target::credentials::{
    LOG_LEVELS, PARAMETER_OF_A_PATH, WORD_SEPARATORS, ends_with_a_user,
};
use crate::target::grep::text_of_a_line_around;
use crate::target::numeric_users::{
    is_a_password_and_not_code, is_a_short_number, password_after_a_url,
};
use crate::target::secrets::{Certainty, DOMAIN_IN_CAPITALS, Secret, SecretKind, is_a_user};
use crate::target::signed_users::{
    START_OF_ANOTHER_ADDRESS, is_a_signed_user, until_the_end_of_a_password,
};
use crate::url_terms::URL_START;

const SIGNS_IN_A_ROUTE: &str = "-_";
const COLUMN_SEPARATORS: [char; 3] = [',', ';', '|'];
const ENDS_OF_A_WORD: [char; 3] = ['/', '?', '#'];

static ADDRESS_AFTER_A_COLON: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(&format!("(?i):{URL_START}")).unwrap());
static PARAMETERS_OF_A_PATH: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(PARAMETER_OF_A_PATH).unwrap());

pub fn passwords_of_leading_users(text: &str) -> Vec<Secret> {
    let mut start_of_the_address = 0;
    let mut secrets = Vec::new();
    for colon in ADDRESS_AFTER_A_COLON.find_iter(text) {
        let before = &text[start_of_the_address..colon.start()];
        start_of_the_address = colon.start() + 1;
        let address = until_the_end_of_a_password(&text[start_of_the_address..]);
        let password = password_after_a_url(address)
            .filter(|rest| is_a_credential(before, rest) && !has_columns(address, rest));
        if let Some(password) = password {
            let end = start_of_the_address + address.len();
            secrets.push(Secret {
                range: end - password.len()..end,
                kind: SecretKind::Password,
                certainty: Certainty::Sure,
            });
        }
    }
    secrets
}

fn is_a_credential(before: &str, after_the_address: &str) -> bool {
    let word = before.split_whitespace().next_back().unwrap_or_default();
    let mut pieces = pieces_from_the_end(word);
    let user = text_of_a_line_around(pieces.next().unwrap_or_default());
    let is_a_common_line =
        is_a_short_number(user) || pieces.any(|piece| LOG_LEVELS.contains(&piece));
    is_a_leading_user(user)
        && !after_the_address.starts_with(START_OF_ANOTHER_ADDRESS)
        && !starts_with_a_lowercase_word(after_the_address)
        && (!is_a_common_line || is_a_password_and_not_code(after_the_address))
}

pub fn ends_with_a_leading_user(text: &str) -> bool {
    pieces_from_the_end(text)
        .next()
        .map(text_of_a_line_around)
        .is_some_and(|user| is_a_leading_user(user) && is_a_user(user))
}

fn pieces_from_the_end(text: &str) -> impl Iterator<Item = &str> {
    text.rsplit(|character: char| character == ':' || WORD_SEPARATORS.contains(character))
}

fn is_a_leading_user(user: &str) -> bool {
    ends_with_a_user(user) || is_a_signed_user(user) || DOMAIN_IN_CAPITALS.is_match(user)
}

fn has_columns(address: &str, after_the_address: &str) -> bool {
    PARAMETERS_OF_A_PATH
        .replace_all(&address[..address.len() - after_the_address.len()], "")
        .contains(COLUMN_SEPARATORS)
}

pub fn starts_with_a_lowercase_word(text: &str) -> bool {
    text.split_once(ENDS_OF_A_WORD).is_some_and(|(word, _)| {
        !word.is_empty()
            && word
                .chars()
                .all(|character| character.is_lowercase() || SIGNS_IN_A_ROUTE.contains(character))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn found(text: &str) -> Vec<&str> {
        passwords_of_leading_users(text)
            .into_iter()
            .map(|secret| &text[secret.range])
            .collect()
    }

    #[test]
    fn the_password_is_the_word_after_the_address_of_a_user() {
        for (line, expected) in [
            ("maria:https://l.br/a:Abc/d", vec!["Abc/d"]),
            ("maria:https://l.br/a:/Abc/d e/f", vec!["/Abc/d"]),
            ("maria:https://l.br/a;b=1:Abc/d", vec!["Abc/d"]),
            ("a/b.txt-12-maria:https://l.br/a:Abc/d", vec!["Abc/d"]),
            ("maria:https://l.br/a;b=1;c=:Abc/d", vec!["Abc/d"]),
            ("x maria:HTTPS://l.br:80/a/b.php:abc", vec!["abc"]),
            ("a.sql:maria:https://l.br/a:Abc", vec!["Abc"]),
            ("a/b.cnf:12:maria:https://l.br/a:Abc", vec!["Abc"]),
            (
                "a:https://l.br/a:B/c b:https://l.br/a:D/e",
                vec!["B/c", "D/e"],
            ),
            ("maria:https://l.br/a:Abc.1/d", vec!["Abc.1/d"]),
            ("1234/56789-0:https://l.br/a:Abc", vec!["Abc"]),
            ("LOJA/maria:https://l.br/a:Abc", vec!["Abc"]),
            ("a:b:https://l.br/a:Abc/d", vec!["Abc/d"]),
            ("12:maria:https://l.br/a:Abc/d", vec!["Abc/d"]),
            ("a.bak:12:maria:https://l.br/a:Abc/d", vec!["Abc/d"]),
            ("ERROR:maria:https://l.br/a:Abc1/d", vec!["Abc1/d"]),
            ("a:https://l.br/a:B/c,https://l.br/b", vec!["B/c"]),
            ("['a:https://l.br/a:B/c','https://l.br/b']", vec!["B/c"]),
            ("a:https://l.br/a:B;2;https://l.br/b", vec!["B;2"]),
            ("12345:https://l.br/a:Abc1/d", vec!["Abc1/d"]),
            ("123456789:https://l.br/a:Abc/d", vec!["Abc/d"]),
            (
                "a:https://l.br/a:B/c,b:https://l.br/a:D/e",
                vec!["B/c,b", "D/e"],
            ),
            (r#"{"a":"b:https://l.br/a:C/d","e":1}"#, vec!["C/d"]),
        ] {
            assert_eq!(found(line), expected, "{line}");
        }
    }

    #[test]
    fn a_route_a_file_and_a_line_are_not_a_user_and_a_password() {
        for line in [
            "https://l.br/a:Abc/d",
            ":https://l.br/a:Abc/d",
            "a.sql:https://l.br/a:Abc/d",
            "a/b.cnf:12:https://l.br/a:Abc/d",
            "a/b:https://l.br/a:Abc/d",
            "INFO:root:https://l.br/a:abc",
            "url:https://l.br/a:Abc/d",
            "INFO:https://l.br/a:Abc/d",
            "maria:https://l.br/a",
            "maria:https://l.br:80/a",
            "maria:https://l.br/a?b=c:Abc/d",
            "maria:https://l.br/a:abc/d",
            "maria:https://l.br/a:a_b-c?d=1",
            "maria:https://l.br/a/https://l.br/b",
            "maria:l.br/a:Abc/d",
            "12345:https://l.br/a:Abc/d",
            "maria:https://l.br/a,b:Abc/d",
            "maria:https://l.br/a;b:Abc/d",
            "maria:https://l.br/a;b=1,c:Abc/d",
            "maria:https://l.br/a|b:Abc/d",
        ] {
            assert_eq!(found(line), Vec::<&str>::new(), "{line}");
        }
    }
}
