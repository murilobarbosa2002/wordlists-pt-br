use std::borrow::Cow;
use std::sync::LazyLock;

use percent_encoding::{NON_ALPHANUMERIC, utf8_percent_encode};
use regex::{Captures, Regex};

use crate::target::credentials::LOG_LEVELS;
use crate::target::urls::REQUEST_METHODS;

const START_OF_A_BYTE: &str = "\\x";
const SIGNS_AFTER_A_PATH: &str = "|;,)";

static WORD_WITH_BYTES: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"[^\s"'\\]*\\{1,2}x[0-9A-Fa-f]{2}[^\s"']*"#).unwrap());
static LETTER_IN_UTF8: LazyLock<Regex> = LazyLock::new(|| {
    let next = r"\\{1,2}x[89ABab][0-9A-Fa-f]";
    Regex::new(&format!(
        r"\\{{1,2}}x(?:[CDcd][0-9A-Fa-f]{next}|[Ee][0-9A-Fa-f](?:{next}){{2}}|[Ff][0-4](?:{next}){{3}})"
    ))
    .unwrap()
});
static BYTE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\\x([0-9A-Fa-f]{2})").unwrap());
static REQUEST: LazyLock<Regex> = LazyLock::new(|| {
    let methods = REQUEST_METHODS
        .into_iter()
        .filter(|method| !LOG_LEVELS.contains(method))
        .collect::<Vec<_>>()
        .join("|");
    let whole_path = r#"[^\s"]*[\ \t]HTTP/"#;
    let path_in_a_column = r#"(?: \\x[0-9A-Fa-f]{2} | [^\s"\\|;,] )*"#;
    Regex::new(&format!(
        r#"(?x)
        \b (?: {methods} ) "? (?: [\ \t]+ | [\ \t]* [|;,] [\ \t]* ) "?
        (?: https?:// | / ) (?: {whole_path} | {path_in_a_column} )
        "#
    ))
    .unwrap()
});

pub fn with_the_letters_of_a_log(text: &str) -> Cow<'_, str> {
    if !text.contains(START_OF_A_BYTE) {
        return Cow::Borrowed(text);
    }
    let text = WORD_WITH_BYTES.replace_all(text, |word: &Captures| {
        with_the_letters_in_utf8(&word[0]).into_owned()
    });
    let text = REQUEST.replace_all(&text, |request: &Captures| {
        with_the_other_letters(&request[0]).into_owned()
    });
    Cow::Owned(text.into_owned())
}

fn with_the_letters_in_utf8(word: &str) -> Cow<'_, str> {
    let start_of_the_path = word.find('/').unwrap_or(word.len());
    LETTER_IN_UTF8.replace_all(word, |written: &Captures| {
        let place = written.get_match();
        let bytes: Vec<u8> = BYTE
            .captures_iter(place.as_str())
            .filter_map(|byte| byte_in(&byte))
            .collect();
        match std::str::from_utf8(&bytes) {
            Ok(letter) if start_of_the_path < place.start() => {
                letter_in_a_path(letter, &word[place.end()..])
            }
            Ok(letter) => letter.to_owned(),
            Err(_) => place.as_str().to_owned(),
        }
    })
}

fn with_the_other_letters(request: &str) -> Cow<'_, str> {
    BYTE.replace_all(request, |written: &Captures| {
        match byte_in(written).filter(|byte| !byte.is_ascii()) {
            Some(byte) => letter_in_a_path(
                &char::from(byte).to_string(),
                &request[written.get_match().end()..],
            ),
            None => written[0].to_owned(),
        }
    })
}

fn byte_in(written: &Captures) -> Option<u8> {
    u8::from_str_radix(&written[1], 16).ok()
}

fn letter_in_a_path(letter: &str, after: &str) -> String {
    let is_the_end_of_the_path = after
        .chars()
        .next()
        .is_none_or(|sign| sign.is_whitespace() || SIGNS_AFTER_A_PATH.contains(sign));
    if letter.trim().is_empty() && !is_the_end_of_the_path {
        utf8_percent_encode(letter, NON_ALPHANUMERIC).to_string()
    } else {
        letter.to_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_read(cases: &[(&str, &str)]) {
        for (written, plain) in cases {
            assert_eq!(with_the_letters_of_a_log(written), *plain, "{written}");
        }
    }

    #[test]
    fn a_letter_in_utf8_is_undone_anywhere() {
        assert_read(&[
            (r"GET /servi\xC3\xA7os/lista", "GET /serviços/lista"),
            (r"GET /servi\xc3\xa7os/lista", "GET /serviços/lista"),
            (r"GET /\xC3\xA1rea", "GET /área"),
            (r"GET /a\xC3\xA7\xC3\xA3o/", "GET /ação/"),
            (r"GET /pre\xE2\x82\xACo", "GET /pre€o"),
            (r"GET /\xF0\x9F\x98\x80", "GET /\u{1f600}"),
            (r#"{"uri":"/servi\\xC3\\xA7os"}"#, "{\"uri\":\"/serviços\"}"),
            (r"senha=cora\xC3\xA7ao2024", "senha=coraçao2024"),
            (r"senha=cora\xC3\xA7\x09", r"senha=coraç\x09"),
            (r"a.log:9:GET /\xC3\xA1rea", "a.log:9:GET /área"),
            (
                "GET /\\xC3\\xA1rea\r\nGET /\\xC3\\xA9\n",
                "GET /área\r\nGET /é\n",
            ),
        ]);
    }

    #[test]
    fn a_space_in_utf8_does_not_split_a_path() {
        assert_read(&[
            (r"/minha\xC2\xA0conta/entrar", "/minha%C2%A0conta/entrar"),
            (r"/painel\xC2\xA0", "/painel\u{a0}"),
            (r"GET|/painel\xC2\xA0|200", "GET|/painel\u{a0}|200"),
            (r"GET;/painel\xC2\xA0;200", "GET;/painel\u{a0};200"),
            (r"GET,/painel\xC2\xA0,200", "GET,/painel\u{a0},200"),
            (r"(/painel\xC2\xA0)", "(/painel\u{a0})"),
            (r"GET /painel\xA0 HTTP/1.1", "GET /painel\u{a0} HTTP/1.1"),
            (r"/painel\xC2\xA0?pagina=2", "/painel%C2%A0?pagina=2"),
            (r"maria\xC2\xA0/minha/", "maria\u{a0}/minha/"),
        ]);
    }

    #[test]
    fn another_letter_is_undone_only_in_a_request() {
        assert_read(&[
            (r"GET /servi\xE7os/lista", "GET /serviços/lista"),
            (r"GET /servi\xe7os:lista", "GET /serviços:lista"),
            (r"GET /a\xe7\xe3o", "GET /ação"),
            (r"GET /login/jo\xe3o:Abc123", "GET /login/joão:Abc123"),
            (r"GET /n\xB0/lista", "GET /n°/lista"),
            (r"GET /minha\xA0conta", "GET /minha%C2%A0conta"),
            (r"GET /a\x22b/servi\xE7os", r"GET /a\x22b/serviços"),
            (
                r"GET /a;b=1,2|3/servi\xE7os HTTP/1.1",
                "GET /a;b=1,2|3/serviços HTTP/1.1",
            ),
            (
                r"GET http://loja.exemplo:8080/servi\xE7os",
                "GET http://loja.exemplo:8080/serviços",
            ),
            (
                r"10.0.0.5|GET|/servi\xE7os|200",
                "10.0.0.5|GET|/serviços|200",
            ),
            (r"GET | /servi\xE7os | 200", "GET | /serviços | 200"),
            (r"GET;/servi\xE7os;200", "GET;/serviços;200"),
            (r"GET,/servi\xE7os,200", "GET,/serviços,200"),
            (r#""GET","/servi\xE7os""#, "\"GET\",\"/serviços\""),
            (r"/servi\xE7os/lista", r"/servi\xE7os/lista"),
            (r"TARGET /servi\xE7os", r"TARGET /servi\xE7os"),
        ]);
    }

    #[test]
    fn an_account_of_windows_stays() {
        for text in [
            r"LOJA\xb12maria:Abc123",
            r"/entrar;LOJA\xb12maria:Abc123",
            r"recon/notas.txt:12:LOJA\xadmin/Abc123",
            r"https://loja.exemplo/entrar;LOJA\xfelipe:Abc123",
            r"GET /login/LOJA\\xfelipe/Abc123",
            r"GET /login/LOJA\x5Cmaria/Abc123",
            r"10.0.0.5|GET|/entrar|LOJA\xfelipe:Abc123|200",
            r"10.0.0.5;GET;/entrar;LOJA\xfelipe:Abc123;200",
            r"10.0.0.5,GET,/entrar,LOJA\xfelipe:Abc123,200",
            r"10.0.0.5;POST /entrar;LOJA\xfelipe/Abc123;200",
            r"POST /entrar;LOJA\xfelipe/Abc123 200",
            r#""GET /entrar" LOJA\xfelipe:Abc123"#,
            "curl -X POST\nhttps://loja.exemplo/LOJA\\xfelipe/Abc123",
            "GET |\n/LOJA\\xfelipe/Abc123",
            r"TRACE https://loja.exemplo/LOJA\xfelipe/Abc123",
        ] {
            assert_eq!(with_the_letters_of_a_log(text), text);
        }
    }

    #[test]
    fn what_is_not_a_letter_of_a_log_stays() {
        for text in [
            "/usuarios/lista",
            r"C:\xampp\htdocs",
            r"senha=\xC3\x28",
            r"GET /painel\x22",
            r"GET /a\x2Fb",
            r"GET /a\xC",
        ] {
            assert_eq!(with_the_letters_of_a_log(text), text);
        }
    }

    #[test]
    fn a_huge_line_is_read_only_once() {
        for (start, written, plain) in [
            ("GET /", r"\xe7", "ç"),
            ("GET /", r"/a\xe7", "/aç"),
            ("/", r"a\xe7", r"a\xe7"),
            ("", r"a\xC3\xA7", "aç"),
            ("", r"GET /a\xe7 ", "GET /aç "),
        ] {
            let line = format!("{start}{}", written.repeat(100_000));
            let expected = format!("{start}{}", plain.repeat(100_000));
            assert!(
                with_the_letters_of_a_log(&line) == expected,
                "{start}{written}"
            );
        }
    }
}
