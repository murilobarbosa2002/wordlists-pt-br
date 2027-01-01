use std::cell::LazyCell;
use std::ops::Range;
use std::sync::LazyLock;

use percent_encoding::percent_decode_str;
use regex::Regex;

use crate::target::credentials::{
    LONGEST_USER, PARAMETER_OF_A_PATH, WORD_SEPARATORS, is_a_mac_address, is_a_time,
    last_word_outside_quotes,
};
use crate::target::leading_users::ends_with_a_leading_user;
use crate::target::passwords_in_paths::{has_colons_of_its_own, is_a_name, starts_with_a_route};
use crate::target::secrets::{Secret, is_a_user, looks_like_a_credential};
use crate::target::signed_users::{SIGNS_BEFORE_ANOTHER_URL, START_OF_ANOTHER_ADDRESS};
use crate::target::{SYMBOLS_IN_A_PARAMETER, clean_name};
use crate::terms::TermKind;
use crate::url_terms::URL_START;

const SEPARATORS: &str = ":;,|";
const COLUMN_SEPARATORS: [char; 3] = [';', ',', '|'];
const SIGNS_OF_ANOTHER_VALUE: &str = "&=?#'(){}";

static END_OF_A_QUERY: LazyLock<Regex> = LazyLock::new(|| {
    let signs = regex::escape(SIGNS_BEFORE_ANOTHER_URL);
    Regex::new(&format!(
        r#"(?i)[\s"<>]|['`](?:[),;\]}}]|$)|[{signs}]+{URL_START}"#
    ))
    .unwrap()
});
static START_OF_A_PARAMETER: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"&[^\s&=;,|/]+=").unwrap());
static USER_AND_ADDRESS: LazyLock<Regex> = LazyLock::new(|| {
    let separators = regex::escape(WORD_SEPARATORS);
    let site = format!(r"(?:(?i:{URL_START})[^\s/:{separators}]+|[\w-]+(?:\.[\w-]+)+)(?::[0-9]+)?");
    let path = format!(r"/(?:[^\s/:{separators}](?:[^\s:{separators}]|{PARAMETER_OF_A_PATH})*)?");
    Regex::new(&format!(
        r"^(.+)[{SEPARATORS}](?:{site}(?:{path})?|{path})$"
    ))
    .unwrap()
});
static WORD_WITH_INITIALS: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^\p{Lu}?\p{Ll}*(?:\p{Lu}{1,5}\p{Ll}{2,})*(?:\p{Lu}{2,5}e?)?$").unwrap()
});
static LETTER_AFTER_A_DIGIT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^[0-9]+\p{Alphabetic}|[0-9](?:\p{Ll}|\p{Lu}\p{Ll}?(?:\P{Ll}|$))").unwrap()
});

pub fn passwords_of_logins_after_a_query(text: &str) -> Vec<Secret> {
    let mut secrets = Vec::new();
    let mut start_of_the_last_query = 0;
    let mut position = 0;
    while let Some(mark) = text[position..].find('?') {
        let start = position + mark + 1;
        let query = until_the_end_of_a_query(&text[start..]);
        let before = &text[start_of_the_last_query..start - 1];
        secrets.extend(
            passwords_in(query, before)
                .into_iter()
                .map(|range| looks_like_a_credential(start + range.start..start + range.end)),
        );
        start_of_the_last_query = start;
        position = start + query.len();
    }
    secrets
}

fn until_the_end_of_a_query(text: &str) -> &str {
    &text[..END_OF_A_QUERY
        .find(text)
        .map_or(text.len(), |end| end.start())]
}

fn passwords_in(query: &str, before: &str) -> Vec<Range<usize>> {
    let is_after_a_user = LazyCell::new(|| {
        USER_AND_ADDRESS
            .captures(last_word_outside_quotes(before))
            .and_then(|groups| groups.get(1))
            .is_some_and(|text| ends_with_a_leading_user(text.as_str()))
    });
    let next_parameters = START_OF_A_PARAMETER
        .find_iter(query)
        .map(|parameter| parameter.start());
    let mut start = 0;
    let mut passwords = Vec::new();
    for end in next_parameters.chain([query.len()]) {
        let password = start_of_a_password(&query[start..end], || *is_after_a_user);
        passwords.extend(password.map(|password| start + password..end));
        start = end;
    }
    passwords
}

fn start_of_a_password(parameter: &str, is_after_a_user: impl Fn() -> bool) -> Option<usize> {
    let (name, value) = parameter.split_at(length_of_a_name_with_a_value(parameter));
    start_in_a_value(value, is_after_a_user)
        .map(|start| name.len() + start)
        .into_iter()
        .chain(start_in_a_name_with_a_value(name))
        .chain(start_in_a_name_without_a_value(parameter))
        .min()
}

fn length_of_a_name_with_a_value(text: &str) -> usize {
    let column = text.split(COLUMN_SEPARATORS).next().unwrap_or_default();
    column.find('=').map_or(0, |sign| sign + 1)
}

fn start_in_a_value(value: &str, is_after_a_user: impl Fn() -> bool) -> Option<usize> {
    let separators: Vec<usize> = value
        .match_indices(|sign| SEPARATORS.contains(sign))
        .map(|(position, _)| position)
        .collect();
    let after_a_user_in_the_value = separators
        .windows(2)
        .find(|pair| is_a_user_between(value, pair[0], pair[1]))
        .map(|pair| pair[1] + 1);
    after_a_user_in_the_value
        .or_else(|| {
            let first = separators.first().filter(|_| is_after_a_user())?;
            Some(first + 1)
        })
        .filter(|start| {
            let mut pieces = value[*start..].split('&').skip(1);
            pieces.any(gives_a_name_that_is_not_a_word)
        })
}

fn start_in_a_name_with_a_value(name: &str) -> Option<usize> {
    let (before, last_piece) = name.rsplit_once(':')?;
    (before.contains(':') && LETTER_AFTER_A_DIGIT.is_match(last_piece)).then_some(before.len() + 1)
}

fn start_in_a_name_without_a_value(parameter: &str) -> Option<usize> {
    let mut start = 0;
    parameter.split('&').find_map(|piece| {
        let start_of_the_piece = start;
        start += piece.len() + 1;
        piece
            .split_once(':')
            .filter(|(name, _)| name.chars().all(can_be_in_a_name) && !has_colons_of_its_own(name))
            .filter(|_| length_of_a_name_with_a_value(piece) == 0)?;
        piece
            .match_indices(':')
            .map(|(colon, _)| colon + 1)
            .find(|after| !starts_with_a_route(&piece[*after..]))
            .map(|after| start_of_the_piece + after)
    })
}

fn is_a_user_between(value: &str, before: usize, after: usize) -> bool {
    let (user, secret) = (&value[before + 1..after], &value[after + 1..]);
    let is_in_a_group = |is_a_pair: fn(&str, &str) -> bool| {
        is_a_pair(&value[..before], &value[before + 1..]) && is_a_pair(&value[..after], secret)
    };
    let is_empty_or_a_number = user.bytes().all(|byte| byte.is_ascii_digit());
    user.chars().take(LONGEST_USER + 1).count() <= LONGEST_USER
        && !user.starts_with('/')
        && !user.contains(|sign| SIGNS_OF_ANOTHER_VALUE.contains(sign))
        && (is_a_user(user) || (is_empty_or_a_number && value[before..].starts_with(':')))
        && !is_in_a_group(is_a_time)
        && !is_in_a_group(is_a_mac_address)
        && !secret.starts_with(START_OF_ANOTHER_ADDRESS)
}

fn can_be_in_a_name(character: char) -> bool {
    character.is_alphanumeric() || character == '%' || SYMBOLS_IN_A_PARAMETER.contains(character)
}

fn gives_a_name_that_is_not_a_word(piece: &str) -> bool {
    let end = piece
        .find(|sign| !can_be_in_a_name(sign))
        .unwrap_or(piece.len());
    let name = percent_decode_str(&piece[..end]).decode_utf8_lossy();
    clean_name(&name, TermKind::Parameter).is_some()
        && !name
            .split(|sign| SYMBOLS_IN_A_PARAMETER.contains(sign))
            .all(|word| is_a_name(word) || WORD_WITH_INITIALS.is_match(word))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn found(text: &str) -> Vec<&str> {
        passwords_of_logins_after_a_query(text)
            .into_iter()
            .map(|secret| &text[secret.range])
            .collect()
    }

    #[test]
    fn the_password_with_an_ampersand_after_a_query_and_a_user_is_found() {
        for before in [
            "https://l.br/a?b=1:ana.x:",
            "https://l.br/a?b=1;ana.x;",
            "https://l.br/a?b=1,ana.x,",
            "https://l.br/a?b=1|ana.x|",
            "https://l.br/a?b=1;ana.x:",
            "https://l.br/a?b=1:ana@l.br:",
            r"https://l.br/a?b=1:LOJA\ana:",
            "https://l.br/a?b=1;LOJA/ana;",
            "https://l.br/a?b=1:[NOT_SAVED]:",
            "https://l.br/a?b=1::",
            "https://l.br/a?b=1:98:",
            "https://l.br/a?b=10:12:",
            "https://l.br/a?b=10:ab:",
            "https://l.br/a?b=1,12345,",
            "https://l.br/a?b=1:529.982.247-25:",
            "https://l.br/a?b=1;11.222.333/0001-81;",
            "https://l.br/a?b:c=1:ana.x:",
            "https://l.br/a?b=1&c=2:ana.x:",
            "https://l.br/a?b=:ana.x:",
            "https://l.br/a?b;ana.x;",
            "https://l.br?b=1:ana.x:",
            "l.br/a?b=1:ana.x:",
            "/a?b=1:ana.x:",
            "https://l.br/a?b=https://m.br/c;ana.x;",
            "ana.x:https://l.br/a?b=1:",
            "ana.x:https://l.br?b=1:",
            "ana.x:HTTPS://l.br:8443/a/c?b=1:",
            "ana.x:https://l.br/a;c=2?b=1:",
            "ana@l.br:https://l.br/a?b=1:",
            "LOJA/ana:https://l.br/a?b=1:",
            "11.222.333/0001-81:https://l.br/a?b=1:",
            "ana.x;l.br/a?b=1;",
            "ana.x:/a?b=1:",
            "ana.x:/?b=1:",
            "a.txt:12:ana.x:https://l.br/a?b=1:",
            "a/b.txt-12-ana.x:https://l.br/a?b=1:",
            "x ana.x|l.br:8443/a?b=1|",
        ] {
            for ending in [
                "Abc&Xyz1",
                "&Xyz1",
                "Abc&def&Xyz1",
                "Abc&%C3%A7Xyz1",
                "Abc&Xyz1!z",
            ] {
                let text = format!("{before}{ending}");
                assert_eq!(found(&text), [ending], "{text}");
            }
        }
    }

    #[test]
    fn the_password_ends_where_another_text_starts() {
        let login = "https://l.br/a?b=1:ana.x:";
        for after in [
            " ok",
            "\",200",
            "<br>",
            "')",
            "`;",
            "&c=2",
            "&c:d=2",
            ",https://l.br/b",
            "|HTTPS://l.br/b?c=1",
            "`https://l.br/b",
        ] {
            let text = format!("{login}Abc&Xyz1{after}");
            assert_eq!(found(&text), ["Abc&Xyz1"], "{text}");
        }
        for column in [";c=2", ",c=2", "|c=2", "/c=2"] {
            let ending = format!("Abc&Xyz1{column}");
            assert_eq!(found(&format!("{login}{ending}")), [&ending]);
        }
        assert_eq!(found(&format!("{login}A=b&Xyz1")), ["A=b&Xyz1"]);
        for login in [login, "ana.x:https://l.br/a?b=1:"] {
            let text = format!("{login}A&Bc1d,{login}E&Fg2h");
            assert_eq!(found(&text).len(), 2, "{text}");
            assert!(found(&text).contains(&"E&Fg2h"), "{text}");
        }
    }

    #[test]
    fn a_password_after_a_parameter_without_a_value_is_found() {
        for (text, expected) in [
            ("https://l.br/a?sair:Abc1", "Abc1"),
            ("https://l.br/a?sair::Abc1", "Abc1"),
            ("https://l.br/a?sair:ana:Abc1", "Abc1"),
            ("https://l.br/a?sair:Abc1:200", "Abc1:200"),
            ("https://l.br/a?sair:Abc1;b=2", "Abc1;b=2"),
            ("https://l.br/a?sair:ana:Abc1,b=2", "Abc1,b=2"),
            ("https://l.br/a?sair:Abc1|b=2", "Abc1|b=2"),
            ("https://l.br/a?b=1&sair:Abc1", "Abc1"),
            ("https://l.br/a?b=1:ana&cia:Abc1", "Abc1"),
            ("12:ana:https://l.br/a?sair:Abc1", "Abc1"),
            ("https://l.br/a?sair:ana.x:1Abc=x", "1Abc=x"),
            ("https://l.br/a?b=1&sair:ana.x:Ab1c=x&d=2", "Ab1c=x"),
        ] {
            assert_eq!(found(text), [expected], "{text}");
        }
    }

    #[test]
    fn a_common_query_has_no_password() {
        for query in [
            "hora=10:30:00&aba2",
            "inicio=2026-12-30T10:30:00&aba2",
            "inicio=2026-12-30T10:30:00-03:00&aba2",
            "placa=00:1a:2b:3c:4d:5e&aba2",
            "mapa=-46.7,-23.6,-46.5,-23.4&aba2",
            "itens=1,2,3&aba2",
            "campos=id,,valor&aba2",
            "form:abas:cpf=1&aba2",
            "b=1&aba2",
            "b=1:2&aba2",
            "b=1:ana.x:Abc1",
            "b=1:ana.x:Abc&c=2&aba2",
            "b=https://m.br:8443/c&aba2",
            "b=1,otpauth://c?d&aba2",
            "ordem=nome:cidade:asc&pagina=2",
            "ordem=nome:cidade:asc&_1735600000",
            "ordem=nome:cidade:asc&8f3a21cb90",
            "form:abas:j_idt45_input=1&form:abas:cpf=2",
            "form:abas:_idJsp12=1&form:nota:numeroNFSe=2",
            "form:tabela:itens[0].nome2=1",
            "form:item3d=1",
            "form:abas:endereco2Cidade=1",
            "form:abas:j_id45InputDate=1",
            "_has:Group:member:_id=1&_count=2",
            "form:campo",
            "2026-12-30T10:20:30",
            "urn:li:activity:a1b",
            "md5:3f2b",
            "pagina:2&ordem:nome",
            "|ana:Abc1|GET|/a",
        ] {
            let text = format!("https://l.br/a?{query}");
            assert_eq!(found(&text), Vec::<&str>::new(), "{text}");
        }
        for text in [
            "https://l.br:8443/a?b=1:Abc&Xyz1",
            "l.br:8443/a?b=1:Abc&Xyz1",
            "url:https://l.br/a?b=1:Abc&Xyz1",
            "10.0.0.5|GET|/a?b=1:2&Xyz1|200",
            "10.0.0.5;GET;/a?b=1;200;https://l.br/c?d=2&Xyz1",
            "https://l.br/a?b=1,https://l.br/c?d=2&Xyz1",
            "a('/b?c=1'),d,e,a('https://l.br/f');g&&h(i),1&j.k2l",
            "a?b:c(`https://l.br/d/e`).f(g)",
        ] {
            assert_eq!(found(text), Vec::<&str>::new(), "{text}");
        }
    }

    #[test]
    fn a_text_with_a_sign_of_another_value_is_not_a_user() {
        for sign in "&=?#'(){}".chars() {
            let text = format!("https://l.br/a?b=1:c{sign}d:e&aba2");
            assert_eq!(found(&text), Vec::<&str>::new(), "{text}");
        }
    }

    #[test]
    fn a_word_after_an_ampersand_is_a_parameter() {
        for name in [
            "debug",
            "mostrarTudo",
            "MOSTRAR",
            "v2",
            "2026",
            "_embed",
            "nocache_",
            "no__cache",
            "incluir-itens",
            "col_2",
            "itens[0]",
            "a$b:c",
            "situa%C3%A7%C3%A3o",
            "getXMLData",
            "comCPFValido",
            "exportarXLSX",
            "NFe",
            "NFSe",
            "tudo).",
        ] {
            let text = format!("https://l.br/a?b=c;d;e&{name}");
            assert_eq!(found(&text), Vec::<&str>::new(), "{text}");
        }
    }

    #[test]
    fn a_user_has_at_most_one_hundred_characters() {
        let with_a_user_of = |length: usize| {
            let text = format!("https://l.br/a?b=1:{}:Abc&Xyz1", "ç".repeat(length));
            found(&text).len()
        };
        assert_eq!(with_a_user_of(100), 1);
        assert_eq!(with_a_user_of(101), 0);
    }

    #[test]
    fn a_huge_query_is_read_only_once() {
        for (piece, expected) in [
            ("&a:b:c", 0),
            ("&a1B", 1),
            (":a", 0),
            ("a?b=1:", 0),
            ("&a=b:c:d&E1f", 100_000),
            ("/", 0),
            (",https://l.br/a?b=c:d:e&F1g", 100_000),
            ("?", 0),
        ] {
            let text = format!("https://l.br/a?b=1:c:{}", piece.repeat(100_000));
            assert_eq!(found(&text).len(), expected, "{piece}");
        }
    }
}
