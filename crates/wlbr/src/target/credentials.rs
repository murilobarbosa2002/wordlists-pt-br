use std::cell::LazyCell;
use std::net::Ipv4Addr;

use crate::target::grep::is_a_file;
use crate::target::sites::Site;
use crate::url_terms::has_scheme;

pub const SCHEME_END: &str = "://";
pub const LONGEST_USER: usize = 100;
const LONGEST_LINE_NUMBER: usize = 5;
pub const NAMES_WITH_COLONS_OF_THEIR_OWN: [&str; 5] = ["arn", "http", "https", "scm", "urn"];
pub const NEVER_IN_A_USER: &str = "/?#&=:(){}[]<>\"'`;,|!";
const NEVER_FIRST_IN_A_SECRET: &str = ":\"'";
pub const LOG_LEVELS: [&str; 10] = [
    "CRITICAL", "DEBUG", "ERROR", "FATAL", "INFO", "NOTICE", "NOTSET", "TRACE", "WARN", "WARNING",
];
const NAMES_OF_AN_ADDRESS: [&str; 10] = [
    "action",
    "endpoint",
    "href",
    "link",
    "location",
    "referer",
    "src",
    "uri",
    "url",
    "view-source",
];
pub const WORD_SEPARATORS: &str = "(){}[]<>\"'`;,|";
pub const PARAMETER_OF_A_PATH: &str = r#"(?:;[\w.-]+=[^\s"'<>;,|?\#]*)"#;
const PIECE_STARTS: [char; 4] = ['/', '?', '&', '#'];

enum Start {
    Scheme,
    SiteOrPath,
}

struct SignPositions {
    start: Start,
    piece_starts: Vec<usize>,
    query_starts: Vec<usize>,
    parameter_ends: Vec<usize>,
    equal_signs: Vec<usize>,
    quotes: Vec<usize>,
    dots: Vec<usize>,
}

pub fn address_before_a_credential(address: &str, next: Option<char>) -> Option<String> {
    let (site, rest) = address.split_at(end_of_the_site(address)?);
    let address = format!("{site}{}", rest.replace("%3A", ":").replace("%3a", ":"));
    let signs = LazyCell::new(|| SignPositions::of(&address));
    address
        .match_indices(':')
        .map(|(position, _)| position)
        .find(|position| {
            *position >= site.len() && starts_a_credential(&address, *position, next, &signs)
        })
        .map(|position| address[..position].to_owned())
}

impl SignPositions {
    fn of(address: &str) -> Self {
        let positions_of = |signs: &[char]| {
            address
                .match_indices(signs)
                .map(|(position, _)| position)
                .collect()
        };
        Self {
            start: if has_scheme(address) {
                Start::Scheme
            } else {
                Start::SiteOrPath
            },
            piece_starts: positions_of(&PIECE_STARTS),
            query_starts: positions_of(&['?', '#']),
            parameter_ends: positions_of(&['&', '#']),
            equal_signs: positions_of(&['=']),
            quotes: positions_of(&['"']),
            dots: positions_of(&['.']),
        }
    }
}

pub fn last_before(positions: &[usize], end: usize) -> Option<usize> {
    let following = positions.partition_point(|position| *position < end);
    positions[..following].last().copied()
}

pub fn first_from(positions: &[usize], start: usize) -> Option<usize> {
    let following = positions.partition_point(|position| *position < start);
    positions.get(following).copied()
}

pub fn length_of_a_user(text: &str) -> usize {
    text.chars()
        .take(LONGEST_USER)
        .take_while(|character| !NEVER_IN_A_USER.contains(*character))
        .map(char::len_utf8)
        .sum()
}

pub fn starts_with_a_domain(word: &str) -> bool {
    let start = word.split(['/', ':']).next().unwrap_or_default();
    start.contains('.') && Site::parse(start).is_some()
}

pub fn ends_with_a_credential(text: &str) -> bool {
    let word = last_word(text);
    let Some((user, secret)) = word.split_once(':') else {
        return false;
    };
    let is_a_disk = user.len() == 1 && secret.starts_with(['/', '\\']);
    let is_an_address = user.parse::<Ipv4Addr>().is_ok() && secret.parse::<u16>().is_ok();
    let is_a_clock = user
        .chars()
        .all(|character| character.is_ascii_digit() || "T-".contains(character));
    let is_something_else = is_a_disk
        || is_an_address
        || is_a_file(user)
        || (is_a_clock && is_a_time(user, secret))
        || NAMES_WITH_COLONS_OF_THEIR_OWN.contains(&user)
        || word.split(':').any(|piece| LOG_LEVELS.contains(&piece));
    !user.is_empty() && !secret.is_empty() && !is_something_else
}

pub fn ends_with_a_user(text: &str) -> bool {
    let word = last_word(text);
    !word.is_empty()
        && !word.contains(':')
        && !is_a_file(word)
        && !LOG_LEVELS.contains(&word)
        && !NAMES_OF_AN_ADDRESS.contains(&word.to_lowercase().as_str())
}

pub fn last_word_outside_quotes(text: &str) -> &str {
    text.rsplit(|character: char| character.is_whitespace() || "\"'<>".contains(character))
        .next()
        .unwrap_or_default()
}

fn last_word(text: &str) -> &str {
    text.rsplit(|character: char| character.is_whitespace() || WORD_SEPARATORS.contains(character))
        .next()
        .unwrap_or_default()
}

fn end_of_the_site(address: &str) -> Option<usize> {
    let is_a_full_address = has_scheme(address);
    let start = if is_a_full_address {
        address.find(SCHEME_END)? + SCHEME_END.len()
    } else {
        0
    };
    let authority_end = start
        + address[start..]
            .find(['/', '?', '#'])
            .unwrap_or(address.len() - start);
    let start = start + length_of_the_login(&address[start..authority_end]);
    let host = host_at(&address[start..authority_end]);
    let host_end = start + host.len();
    let is_a_site = Site::parse(host).is_some();
    if is_a_site && (is_a_full_address || host.contains(['.', '['])) {
        Some(host_end + length_of_the_port(&address[host_end..authority_end]))
    } else {
        (!is_a_full_address && host_end == authority_end).then_some(authority_end)
    }
}

fn length_of_the_login(authority: &str) -> usize {
    let Some((login, host)) = authority.rsplit_once('@') else {
        return 0;
    };
    let name = host_at(host);
    let is_a_host = Site::parse(name).is_some()
        && name.len() + length_of_the_port(&host[name.len()..]) == host.len();
    let starts_with_a_site = login
        .split_once(':')
        .is_some_and(|(first, rest)| first.contains('.') && rest.contains(':'));
    if is_a_host && !starts_with_a_site {
        login.len() + 1
    } else {
        0
    }
}

fn host_at(authority: &str) -> &str {
    let end = if authority.starts_with('[') {
        authority.find(']').map(|position| position + 1)
    } else {
        authority.find(':')
    };
    &authority[..end.unwrap_or(authority.len())]
}

fn length_of_the_port(after_the_host: &str) -> usize {
    after_the_host
        .strip_prefix(':')
        .and_then(|rest| rest.split(':').next())
        .filter(|port| port.parse::<u16>().is_ok())
        .map_or(0, |port| port.len() + 1)
}

fn starts_a_credential(
    address: &str,
    position: usize,
    next: Option<char>,
    signs: &SignPositions,
) -> bool {
    let (before, after) = (&address[..position], &address[position + 1..]);
    let Some(user) = user_before_a_secret(after, next) else {
        return false;
    };
    let piece_start = last_before(&signs.piece_starts, position).map_or(0, |start| start + 1);
    let name = &before[piece_start..];
    let is_in_the_name = |positions: &[usize]| {
        last_before(positions, position).is_some_and(|sign| sign >= piece_start)
    };
    let is_in_a_query = last_before(&signs.query_starts, position).is_some();
    let is_in_a_named_value =
        is_in_a_query && (is_in_the_name(&signs.equal_signs) || has_a_name_after(position, signs));
    let is_a_line_of_a_file = match signs.start {
        Start::Scheme => false,
        Start::SiteOrPath => is_in_the_name(&signs.dots) && is_a_line_number(user),
    };
    !before.ends_with(':')
        && !is_in_the_name(&signs.quotes)
        && !has_colons_of_its_own(name, user)
        && !is_a_time(before, after)
        && !is_a_mac_address(before, after)
        && !is_in_a_named_value
        && !is_a_line_of_a_file
}

fn has_a_name_after(position: usize, signs: &SignPositions) -> bool {
    first_from(&signs.equal_signs, position).is_some_and(|sign| {
        first_from(&signs.parameter_ends, position).is_none_or(|end| sign < end)
    })
}

fn user_before_a_secret(text: &str, next: Option<char>) -> Option<&str> {
    let (user, rest) = text.split_at(length_of_a_user(text));
    let first_of_the_secret = rest.strip_prefix(':')?.chars().next().or(next)?;
    let is_a_secret = !first_of_the_secret.is_whitespace()
        && !NEVER_FIRST_IN_A_SECRET.contains(first_of_the_secret);
    (is_a_secret && !user.is_empty()).then_some(user)
}

fn has_colons_of_its_own(name: &str, user: &str) -> bool {
    starts_with_a_known_name(name, &NAMES_WITH_COLONS_OF_THEIR_OWN)
        || (name.is_empty() && user.len() == 1)
}

pub fn starts_with_a_known_name(text: &str, known_names: &[&str]) -> bool {
    known_names.iter().any(|known| {
        text.strip_prefix(known)
            .is_some_and(|rest| rest.is_empty() || rest.starts_with(':'))
    })
}

pub fn is_a_time(before: &str, after: &str) -> bool {
    let digits_before = before.bytes().rev().take_while(u8::is_ascii_digit).count();
    let digits_after = after.bytes().take_while(u8::is_ascii_digit).count();
    (digits_before, digits_after) == (2, 2)
}

pub fn is_a_mac_address(before: &str, after: &str) -> bool {
    let is_a_separator = |character: char| !character.is_ascii_alphanumeric();
    [
        before.rsplit(is_a_separator).next(),
        after.split(is_a_separator).next(),
    ]
    .into_iter()
    .flatten()
    .all(|pair| pair.len() == 2 && pair.bytes().all(|byte| byte.is_ascii_hexdigit()))
}

fn is_a_line_number(user: &str) -> bool {
    user.len() <= LONGEST_LINE_NUMBER && user.bytes().all(|byte| byte.is_ascii_digit())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn before(text: &str) -> Option<String> {
        address_before_a_credential(text, None)
    }

    #[test]
    fn a_huge_address_with_many_colons_is_read_only_once() {
        for piece in ["x/a.js:12:", "a/b.c:1:2:3x;"] {
            assert_eq!(before(&piece.repeat(200_000)), None, "{piece}");
        }
    }

    #[test]
    fn the_address_stays_and_the_user_and_the_secret_leave() {
        for (text, expected) in [
            (
                "https://loja.exemplo/entrar:maria:Abc123",
                "https://loja.exemplo/entrar",
            ),
            (
                "https://loja.exemplo/:maria:Abc123",
                "https://loja.exemplo/",
            ),
            (
                "https://loja.exemplo/a:b/entrar:maria:Abc",
                "https://loja.exemplo/a:b/entrar",
            ),
            (
                "https://loja.exemplo/entrar?sair:maria:Abc",
                "https://loja.exemplo/entrar?sair",
            ),
            (
                "https://loja.exemplo/a?volta=/b:maria:Abc",
                "https://loja.exemplo/a?volta=/b",
            ),
            (
                "https://loja.exemplo/#/entrar:maria:Abc",
                "https://loja.exemplo/#/entrar",
            ),
            (
                "https://loja.exemplo/entrar:LOJA\\maria:Abc",
                "https://loja.exemplo/entrar",
            ),
            (
                "https://loja.exemplo/entrar:maria@x.exemplo:Abc",
                "https://loja.exemplo/entrar",
            ),
            (
                "https://loja.exemplo/entrar:10:Abc",
                "https://loja.exemplo/entrar",
            ),
            (
                "https://loja.exemplo/entrar:12345:Abc",
                "https://loja.exemplo/entrar",
            ),
            ("https://loja.exemplo:maria:Abc", "https://loja.exemplo"),
            ("https://loja.exemplo:maria:Abc:1", "https://loja.exemplo"),
            (
                "https://loja.exemplo:maria:P@ss/w0rd",
                "https://loja.exemplo",
            ),
            (
                "https://loja.exemplo:maria@x.exemplo:Abc",
                "https://loja.exemplo",
            ),
            (
                "https://loja.exemplo:52998224725:Abc:1",
                "https://loja.exemplo",
            ),
            (
                "https://loja.exemplo:8443:maria:Abc",
                "https://loja.exemplo:8443",
            ),
            ("https://intranet:maria:Abc", "https://intranet"),
            ("https://[2001:db8::1]:maria:Abc", "https://[2001:db8::1]"),
            (
                "https://ana:x@loja.exemplo:8443/a:maria:Abc",
                "https://ana:x@loja.exemplo:8443/a",
            ),
            ("loja.exemplo/entrar:maria:Abc", "loja.exemplo/entrar"),
            ("loja.exemplo:LOJA\\maria:Abc", "loja.exemplo"),
            ("10.0.0.5:8080:maria:Abc", "10.0.0.5:8080"),
            ("loja.exemplo/entrar:10472:Abc", "loja.exemplo/entrar"),
            (
                "https://loja.exemplo./entrar:maria:Abc",
                "https://loja.exemplo./entrar",
            ),
            (
                "https://loja.exemplo/entrar%3Amaria%3aAbc",
                "https://loja.exemplo/entrar",
            ),
            (
                "https://loja.exemplo/a;sessao=1:maria:Abc=1",
                "https://loja.exemplo/a;sessao=1",
            ),
            (
                "https://loja.exemplo/entrar.php:10472:Abc",
                "https://loja.exemplo/entrar.php",
            ),
            ("/entrar:maria:Abc", "/entrar"),
            ("conta/entrar:maria:Abc", "conta/entrar"),
        ] {
            assert_eq!(before(text).as_deref(), Some(expected), "{text}");
        }
    }

    #[test]
    fn the_secret_can_start_with_a_symbol_of_the_url() {
        for start in ["/", "?", "#", "\\", "<", ")", "&", "!!!", "ção"] {
            for address in [
                "https://loja.exemplo/entrar",
                "https://loja.exemplo",
                "loja.exemplo",
            ] {
                assert_eq!(
                    before(&format!("{address}:maria:{start}Abc")).as_deref(),
                    Some(address),
                    "{address} {start}"
                );
            }
        }
    }

    #[test]
    fn colons_of_other_kinds_are_not_a_credential() {
        for text in [
            "https://loja.exemplo/painel",
            "https://loja.exemplo:8443/painel",
            "https://loja.exemplo:8443/pedidos:cancelar",
            "https://loja.exemplo:porta",
            "http://[::1]:8080/painel",
            "https://ana:segredo@loja.exemplo/painel",
            "https://ana:segredo@loja.exemplo:8443/painel",
            "https://ana:se:gredo@loja.exemplo/painel",
            "https://loja.exemplo/:w:/r/painel",
            "https://loja.exemplo/agenda/2026-12-27T12:30:00/painel",
            "https://loja.exemplo/agenda/2026-12-27T12:30-03:00/painel",
            "https://loja.exemplo/servicos/http:grafana:80/proxy/login",
            "https://loja.exemplo/servicos/https:painel:/proxy",
            "https://loja.exemplo/feed/urn:li:activity:123/comentarios",
            "https://loja.exemplo/consulta?form:dados:cpf=1&acao=buscar",
            "https://loja.exemplo/busca?ordem=nome:cidade:asc",
            "https://loja.exemplo/feed/arn:aws:s3:balde/comentarios",
            "https://loja.exemplo/redes/2001:db8::1/portas",
            "https://loja.exemplo/dispositivos/00:1a:2b:3c:4d:5e/status",
            "https://loja.exemplo/mapa/data=!3m1:0x94ce!2s1:0x95/a",
            "https://joao.souza:Abc%3A123@loja.exemplo/painel",
            "https://loja.exemplo/entrar:maria:'",
            "usuario=ana&senha=Abc123&hora=12%3A30",
            "pedidos%3Acancelar",
            "./rotas/web.php:12:Route::get",
            "https://loja.exemplo/a::b::c",
            "https://loja.exemplo/a::b:c",
            "https://loja.exemplo/a?u=https://outro.exemplo:8443/b",
            "https://loja.exemplo/entrar:maria:",
            "https://loja.exemplo/entrar::Abc",
            "https://loja.exemplo/a\",\"b:c:d\"",
            "https://loja.exemplo/entrar:maria:\"",
            "loja.exemplo:443:https",
            "10.0.0.5:22:ssh",
            "src/config.php:120:return;",
            "config.php:120:return;",
            "app.js:1200:12:return",
            "root:x:0:0:root:/root:/bin/bash",
            "maria:Abc:1",
            "12:30:00",
            "2026-12-27T12:30:00",
            "aa:bb:cc:dd:ee:ff",
            "2001:db8:1:2:3:4:5:6",
            ".btn:hover{color:red}",
            "a.btn:hover{color:red;margin:0}",
            "{\"a\":\"b:c:d\"}",
        ] {
            assert_eq!(before(text), None, "{text}");
        }
    }

    #[test]
    fn a_user_has_at_most_one_hundred_characters() {
        let with_a_user_of = |length: usize| {
            before(&format!(
                "https://loja.exemplo/a:{}:Abc",
                "m".repeat(length)
            ))
        };
        assert!(with_a_user_of(100).is_some());
        assert_eq!(with_a_user_of(101), None);
    }

    #[test]
    fn what_comes_after_the_address_says_if_there_is_a_secret() {
        let address = "https://loja.exemplo/entrar:maria:";
        for next in ['<', ')', '`'] {
            assert!(address_before_a_credential(address, Some(next)).is_some());
        }
        for next in [Some(' '), Some('"'), Some('\''), None] {
            assert_eq!(address_before_a_credential(address, next), None);
        }
    }
}
