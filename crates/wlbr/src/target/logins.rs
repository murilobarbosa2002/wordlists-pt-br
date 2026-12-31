use std::ops::Range;
use std::sync::LazyLock;

use percent_encoding::percent_decode_str;
use regex::Regex;

use crate::target::credentials::starts_with_a_domain;

const START: &str = "://";
const OPENING_AND_CLOSING_SIGNS: [(char, char); 6] = [
    ('(', ')'),
    ('[', ']'),
    ('{', '}'),
    ('<', '>'),
    ('"', '"'),
    ('\'', '\''),
];
const SIGNS_AFTER_A_PORT: &str = "&%,;|*\\`";
pub const DETAILS_OF_AN_ADDRESS: [char; 3] = ['/', '?', '#'];
const SCHEMES_OF_A_PAGE: [&str; 4] = ["http", "https", "ws", "wss"];
const LOWEST_PORT_WITH_A_PATH: u16 = 80;

static LOGIN: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"://([^/?\#@&\s"'`<>(){}\[\]:]*)(:[^@\s]+)@"#).unwrap());
static LOGIN_BEFORE_A_HOST: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"://([^/?\#@\s"'<>(){}:]*):([^/?\#@\s"'<>(){}]+)@"#).unwrap());
static LOGIN_WITH_A_PLUS: LazyLock<Regex> = LazyLock::new(|| {
    let user = r#"[^/?\#@&\s"'<>(){}:+]*"#;
    let password = r#"[^/?\#@\s"'<>(){}]*"#;
    Regex::new(&format!(r"://{user}:({password}\+{password})@")).unwrap()
});
static LOGIN_WITH_AN_EMAIL: LazyLock<Regex> = LazyLock::new(|| {
    let part = r#"[^/?\#@\s"'<>(){}:]+"#;
    Regex::new(&format!(r"://{part}@{part}:{part}@")).unwrap()
});
static EMAIL_AND_PASSWORD: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"[:=][\w.%+-]+@[\w-]+(?:\.[\w-]+)+:([^\s/&:]+)(?:[&\s]|$)").unwrap()
});
static PARAMETER: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"&[\w.\[\]-]+=").unwrap());
static FIRST_PARAMETER: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\?[\w.\[\]-]+=").unwrap());
static QUOTE_OF_A_FIELD: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"["'][,:;)\]}>]|[,:;=(\[{]["']"#).unwrap());
static PLACEHOLDER: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(?:[${]\{|[{<][\w.-]+[}>])").unwrap());

pub fn is_a_port(text: &str) -> bool {
    text.parse::<u16>().is_ok()
}

pub fn starts_with_the_port_of_a_site(after_the_user: &str, before_the_user: &str) -> bool {
    let scheme = before_the_user
        .rsplit(|character: char| !character.is_ascii_alphanumeric())
        .next()
        .unwrap_or_default();
    let is_a_page = SCHEMES_OF_A_PAGE
        .iter()
        .any(|page| page.eq_ignore_ascii_case(scheme));
    let has_a_port = is_the_port_of_a_site(text_before_a_sign(after_the_user, |sign| {
        sign == '&' || DETAILS_OF_AN_ADDRESS.contains(&sign)
    }));
    has_a_port
        && (is_a_page
            || FIRST_PARAMETER.is_match(after_the_user)
            || has_a_parameter(after_the_user))
}

fn is_the_port_of_a_site(text: &str) -> bool {
    text.parse::<u16>()
        .is_ok_and(|port| port >= LOWEST_PORT_WITH_A_PATH)
}

pub fn has_a_login_before_a_host(text: &str) -> bool {
    let start_of_a_query = text.find(['?', '&']).unwrap_or(text.len());
    LOGIN_BEFORE_A_HOST.captures_iter(text).any(|groups| {
        let (_, [user, password]) = groups.extract();
        let is_in_a_query = start_of_a_query < groups.get_match().start();
        !(is_in_a_query && is_a_site_and_a_query(user, password))
    })
}

fn is_a_site_and_a_query(user: &str, after_the_user: &str) -> bool {
    let has_a_port = user.starts_with('[')
        || is_the_port_of_a_site(text_before_a_sign(after_the_user, |sign| sign == '&'));
    has_a_parameter(user) || (has_a_port && has_a_parameter(after_the_user))
}

pub fn has_a_login_with_a_plus(text: &str) -> bool {
    LOGIN_WITH_A_PLUS.captures_iter(text).any(|groups| {
        let after_the_user = &groups[1];
        let is_a_port = is_the_port_of_a_site(text_before_a_sign(after_the_user, |sign| {
            sign == '+' || sign == '.' || SIGNS_AFTER_A_PORT.contains(sign)
        }));
        !is_a_port && !has_a_parameter(after_the_user)
    })
}

pub fn has_a_login_with_an_email(text: &str) -> bool {
    LOGIN_WITH_AN_EMAIL.is_match(text)
}

pub fn has_an_email_and_a_password(text: &str) -> bool {
    EMAIL_AND_PASSWORD
        .captures_iter(text)
        .any(|groups| !is_a_port(&groups[1]))
}

pub fn is_a_placeholder(text: &str) -> bool {
    PLACEHOLDER.is_match(text)
}

pub fn has_a_parameter(text: &str) -> bool {
    PARAMETER.is_match(text)
}

pub fn text_before_a_parameter(text: &str) -> &str {
    &text[..PARAMETER
        .find(text)
        .map_or(text.len(), |parameter| parameter.start())]
}

fn text_before_a_sign(text: &str, is_the_sign: impl Fn(char) -> bool) -> &str {
    text.split(is_the_sign).next().unwrap_or_default()
}

pub fn is_a_site(text: &str) -> bool {
    text == "localhost" || starts_with_a_domain(text)
}

pub fn passwords_with_a_sign(text: &str) -> Vec<Range<usize>> {
    let opened_at = OPENING_AND_CLOSING_SIGNS.map(|(opening, _)| text.find(opening));
    let can_close = |sign: char, start: usize| {
        OPENING_AND_CLOSING_SIGNS
            .iter()
            .zip(opened_at)
            .find(|((_, closing), _)| *closing == sign)
            .is_none_or(|(_, opened_at)| opened_at.is_some_and(|opened_at| opened_at < start))
    };
    LOGIN
        .find_iter(text)
        .filter_map(|login| {
            let start = login.start() + login.as_str().rfind(START)?;
            let groups = LOGIN.captures(&text[start..login.end()])?;
            let (user, after_the_user) = (groups.get(1)?, groups.get(2)?);
            let range = start + after_the_user.start() + 1..start + after_the_user.end();
            let password = &text[range.clone()];
            let is_something_else = !password.contains(is_a_sign)
                || starts_with_a_port(password, user.as_str(), |sign| can_close(sign, start))
                || is_a_placeholder(password)
                || has_a_parameter(password)
                || QUOTE_OF_A_FIELD.is_match(after_the_user.as_str());
            (!is_something_else).then_some(range)
        })
        .collect()
}

fn starts_with_a_port(after_the_user: &str, user: &str, can_close: impl Fn(char) -> bool) -> bool {
    let after_the_number = after_the_user.trim_start_matches(|digit: char| digit.is_ascii_digit());
    let has_a_port = is_a_port(&after_the_user[..after_the_user.len() - after_the_number.len()]);
    after_the_number.chars().next().is_some_and(|next| {
        if DETAILS_OF_AN_ADDRESS.contains(&next) {
            has_a_port || is_a_site(user)
        } else {
            has_a_port
                && (SIGNS_AFTER_A_PORT.contains(next) || (is_a_sign(next) && can_close(next)))
        }
    })
}

pub fn has_an_encoded_login(text: &str) -> bool {
    text.contains('%')
        && !passwords_with_a_sign(&percent_decode_str(text).decode_utf8_lossy()).is_empty()
}

fn is_a_sign(character: char) -> bool {
    OPENING_AND_CLOSING_SIGNS
        .iter()
        .any(|(opening, closing)| character == *opening || character == *closing)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn found(text: &str) -> Vec<&str> {
        passwords_with_a_sign(text)
            .into_iter()
            .map(|range| &text[range])
            .collect()
    }

    #[test]
    fn what_comes_after_the_user_can_have_any_sign() {
        for middle in [
            "123456<Abc",
            "01012026;Abc)1",
            "/Abc<1",
            "Abc)1",
            "Abc1)",
            "Abc}1",
            "Abc>1",
            "Abc<1",
            "Abc\"1",
            "Abc1\"",
            "Abc(1",
            "Abc{1",
            "Abc'1",
            ")Abc1",
            "12)Abc",
            "12]Abc",
            "12}Abc",
            "12>Abc",
            "12\"Abc",
            "12'Abc",
            "Ab%40c)1",
            "Abc/x}1",
            "A?b}c",
            "A#b>c",
            "Ab\"c/x",
            "G&2c>1",
            "Ab;c)1",
        ] {
            for (before, after) in [
                ("https://ana:", "@l.br/a"),
                ("mysql://root:", "@10.0.0.5/a"),
                ("https://l.br/a?u=https://ana:", "@l.br"),
                ("ftp://ana:", "@' + l"),
            ] {
                let line = format!("{before}{middle}{after}");
                assert_eq!(found(&line), [middle], "{line}");
            }
        }
    }

    #[test]
    fn every_login_of_a_line_is_found() {
        for (text, expected) in [
            (
                "https://ana:Abc)1@l.br,https://bia:Def)2@l.br",
                vec!["Abc)1", "Def)2"],
            ),
            ("https://l.br:8443/a,https://ana:Abc)1@l.br", vec!["Abc)1"]),
            ("(https://ana:)Abc1@l.br)", vec![")Abc1"]),
        ] {
            assert_eq!(found(text), expected, "{text}");
        }
        assert_eq!(found(&"https://ana:Abc)1@l.br,".repeat(5_000)).len(), 5_000);
    }

    #[test]
    fn a_port_or_a_placeholder_is_not_a_password() {
        for text in [
            "https://l.br/a?b=https://l.br&c=d:e(f)@g",
            "https://l.br/a?b=docker://loja:latest&c[d]=@e",
            "http://loja:8080/a?b=1'&c=@d",
            "http://loja:8080/a?b=1')&c=ana@l.br",
            "http://loja:8080/a?b=1\"&c=@d",
            "<td>ssh://git@l.br:loja/a.git</td><td>ana@l.br",
            "https://l.br/a?b=ssh://git@l.br:loja/a.git&c[d]=e&f=@g",
            "https://l.br/a?b=docker://loja:latest&c[d]=e&f=@g",
            "https://l.br/a?b=docker://loja:20261228&c[d]=e&f=@g",
            "http://localhost:{{port}}/a/@b",
            "\"docker://loja:abc\"),ana@l.br",
            "https://l.br/a?b=https://l.br&c=d:e(f)&g=@h",
            "(https://l.br:8443),ana@l.br",
            "[https://l.br:8443]ana@l.br",
            "{https://l.br:8443}ana@l.br",
            "'https://l.br:8443'ana@l.br",
            "<a href=\"https://l.br:8443\">ana@l.br",
            "<a href=http://loja:8080>ana@l.br",
            "<a href=http://loja:8080/a>ana@l.br",
            "<a>http://loja:8080/a</a><b>ana@l.br",
            "https://l.br:8443<br>ana@l.br",
            "{\"url\":\"http://loja:8080\",\"email\":\"ana@l.br\"}",
            "{\"url\":\"redis://cache:\",\"email\":\"ana@l.br\"}",
            "{\"image\":\"docker://loja:3.1\",\"email\":\"ana@l.br\"}",
            "'docker://loja:abc','ana@l.br",
            "http://loja:\"+port,ana@l.br",
            "[a](https://l.br),b:c@l.br",
            "https://l.br:8443/a(1)/@b",
            "http://loja:8080/{id}/@b",
            "http://l.br:/{id}/@b",
            "fetch(`http://localhost:3000`),s(\"@app\")",
            "`http://${host}:${port}`,ana@l.br",
            "a=`ws://localhost:${t}`;import\"@app/a\"",
            "http://localhost:{port}/a/@b",
            "http://localhost:<port>/@b",
            "https://l.br:8443,200,\"@b\"",
            "http://loja:8080/a,200,\"@b\"",
            "http://loja:8080/a;200;'@b'",
            "a(http://loja:8080/a,[\"@b\"])",
            "https://l.br:8443;200;\"@b\"",
            "**https://l.br:8443**(@b)",
            "https://l.br/a?b=https://l.br:8443&c=(d)&e=@f",
            "https://l.br/a?b=https://l.br&c=10:30&d[e]=f&g=@h",
        ] {
            assert_eq!(found(text), Vec::<&str>::new(), "{text}");
        }
    }

    #[test]
    fn a_number_before_the_end_of_an_address_is_a_port() {
        for sign in "&%,;|*\\`".chars() {
            let line = format!("http://loja:8080{sign}a(b)@l.br");
            assert_eq!(found(&line), Vec::<&str>::new(), "{line}");
        }
    }

    #[test]
    fn a_login_before_a_host_is_not_a_site_and_a_query() {
        for (text, expected) in [
            ("https://ana:Abc@b", true),
            ("https://ana:Abc:d@b", true),
            ("https://ana:Abc&d=1@b", true),
            ("https://ana:Abc&d=1:e@b", true),
            ("https://ana:79&d=1@b", true),
            ("https://ana:8080@b", true),
            ("https://ana:8080&d@b", true),
            ("https://ana&bia:Abc@b", true),
            ("https://ana:80&d=1@b", true),
            ("https://ana&d=1:Abc@b", true),
            ("https://ana:80&d=1@b?c=2", true),
            ("a?b=https://ana:80&d@b", true),
            ("a?b=https://ana:79&d=1@b", true),
            ("a?b=https://ana:Abc&d=1:e@b", true),
            ("a?b=https://loja:80&a=1&b=c://d:e@f", true),
            ("a?b=https://loja:80&d=@b", false),
            ("a=1&b=https://loja:80&d=@b", false),
            ("a?b=https://[::1]:80&d=@b", false),
            ("a?b=https://loja&d=1:2&e=@b", false),
            ("https://loja/a:b@c", false),
        ] {
            assert_eq!(has_a_login_before_a_host(text), expected, "{text}");
        }
    }

    #[test]
    fn a_login_with_a_plus_is_not_a_port_and_a_space() {
        for (text, expected) in [
            ("postgres://ana:Abc+1@10.0.0.5/a", true),
            ("mysql://ana:Abc1+@banco/a", true),
            ("redis://:+Abc1@banco", true),
            ("https://ana:79+Abc@l.br", true),
            ("https://ana:99999+Abc@l.br", true),
            ("http://loja:80+a+@b", false),
            ("http://loja:8080&c=a+b+@d", false),
            ("http://loja:8080,+a+@b", false),
            ("http://loja:8080.+a+@b", false),
            ("docker://loja:latest&c=a+@b", false),
            ("http://loja:8080+a:b+c@d", false),
            ("http://loja+a:b+c@d", false),
            ("https://ana:Abc1@l.br+a", false),
            ("a:b+c@d", false),
        ] {
            assert_eq!(has_a_login_with_a_plus(text), expected, "{text}");
        }
    }

    #[test]
    fn an_encoded_login_is_found_after_decoding() {
        for (text, expected) in [
            ("http://loja:8080/a?b=1%27&c=%40d", false),
            ("http://loja:8080/a?b=1%22%29&c=%40d", false),
            ("https://l.br/a?u=https%3A%2F%2Fana%3AAbc)1%40l.br", true),
            ("https://l.br/a?u=https%3A%2F%2Fana%3AAbc%7D1%40l.br", true),
            (
                "https://l.br/a?u=https%3a%2f%2fana%3aAbc%2Fx%7D1%40l.br",
                true,
            ),
            (
                "https://l.br/a?b=https%3A%2F%2Fl.br%3A8443%2Fc&d[e]=f&g=%40h",
                false,
            ),
            (
                "https://l.br/a?b=https%3A%2F%2Fl.br%2Fc&d=10%3A30&e[f]=g&h=%40i",
                false,
            ),
            (
                "https://l.br/a?b=https%3A%2F%2Fl.br%3A8443%2Fc&d=e%20(10)&f=ana%40l.br",
                false,
            ),
        ] {
            assert_eq!(has_an_encoded_login(text), expected, "{text}");
        }
    }
}
