use std::borrow::Cow;
use std::cell::LazyCell;
use std::sync::LazyLock;

use percent_encoding::percent_decode_str;
use regex::Regex;

use crate::target::credentials::{
    NAMES_WITH_COLONS_OF_THEIR_OWN, SCHEME_END, WORD_SEPARATORS, first_from, is_a_mac_address,
    is_a_time, last_before, starts_with_a_known_name,
};
use crate::target::secrets::{Certainty, Secret, SecretKind};
use crate::target::signed_users::until_the_end_of_a_password;

const NAMES_OF_HASHES: [&str; 4] = ["md5", "sha1", "sha256", "sha512"];
const ENDS_OF_A_NAME: &str = "/?#&=:,;|)]}'*\"<>`\\";
const CLOSING_SIGNS: &str = ")]}'*";
const COLONS: &str = "(?::|%3[Aa])+";
const ENCODED_COLONS: [&str; 2] = ["%3A", "%3a"];

static PATH_BEFORE_A_COLON: LazyLock<Regex> = LazyLock::new(|| {
    let separators = regex::escape(WORD_SEPARATORS);
    let path = format!(r"[^\s:?\#{separators}]*?");
    Regex::new(&format!(
        r"(?x)
        ( [A-Za-z][A-Za-z0-9+.-]* :// [^\s/?\#{separators}]* / {path}
          | (?: ^ | [\s{separators}] ) // [^\s/?\#{separators}]+ / {path}
          | (?: ^ | [\s:={separators}] )
            (?: [\w-]+ (?: \. [\w-]+ )* / {path} | / (?: [^\s/:?\#{separators}] {path} )? )
        ) {COLONS}"
    ))
    .unwrap()
});
static PIECE_BEFORE_A_COLON: LazyLock<Regex> = LazyLock::new(|| {
    let separators = regex::escape(WORD_SEPARATORS);
    Regex::new(&format!(r"^([^\s:?\#{separators}]*?){COLONS}")).unwrap()
});
static WORDS: LazyLock<Regex> = LazyLock::new(|| {
    let short_word = "Id|In|Up|To|By|No|On|Of|As|Is|It|De|Da|Do|Em|Os|Ou";
    let word = format!(
        r"(?:\p{{Lu}}+|\p{{Lu}}?\p{{Ll}}+)(?:\p{{Lu}}\p{{Ll}}{{2,}}|{short_word})*(?:\p{{Lu}}{{2,5}})?"
    );
    Regex::new(&format!("^@?{word}(?:[-_.~]{word})*$")).unwrap()
});
static CLEAR_NAME: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(?:$|v?[0-9]|\p{Ll}{3}|\p{Lu}\p{Ll}{2}|\p{Lu}{3,}$)").unwrap());
static NUMBER_OR_VERSION: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?x)^(?:
            v? [0-9]+ (?: \. [0-9]+ )* (?: [-.] (?: [a-z]{2,} | [A-Z]{2,} ) [0-9.]* )*
          | v [0-9]+ (?: alpha | beta ) [0-9]+
          | [0-9a-f]{8} (?: - [0-9a-f]{4} ){3} - [0-9a-f]{12}
        )$",
    )
    .unwrap()
});
static NAME_OF_A_PARAMETER: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^:\p{Ll}\w*(?:$|[\s/?\#(){}<>.,;|&\x22\x27\]-])").unwrap());
static DATE_OR_SIGNS: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(?:[0-9]{4}-[0-9]{2}-[0-9]{2}|\P{L}*$)").unwrap());
static CODE_IN_A_FILE: LazyLock<Regex> = LazyLock::new(|| {
    let name = r"\$?[\w.\[\]-]+";
    let quote = r#"["'`$\[{(]"#;
    Regex::new(&format!(
        r"(?i)^[^:]*\.\w+:(?:(?:[0-9]+:){{1,2}}{name}=|{name}(?:=(?:{quote}|/|[a-z]+://)|\({quote}))"
    ))
    .unwrap()
});
static PARAMETERS: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"^(?:[\w.\[\]-]+=|$|[\s"<>])"#).unwrap());

static QUERY_OR_ANOTHER_TEXT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"(?i)\?|[\s"'<>]|[,;|(\[{][a-z][a-z0-9+.-]*://"#).unwrap());
static NEXT_PARAMETER: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"&[^\s&=]+=").unwrap());

pub fn passwords_in_paths(text: &str) -> Vec<Secret> {
    let mut secrets = Vec::new();
    let mut position = 0;
    let queries = Queries::of(text);
    let colons = LazyCell::new(|| positions_of(':', text));
    let dots = LazyCell::new(|| positions_of('.', text));
    while let Some(groups) = PATH_BEFORE_A_COLON.captures_at(text, position) {
        let path = groups.get(1).map_or("", |path| path.as_str());
        let start_of_the_path = groups.get_match().start();
        let is_in_a_query = queries.contain(start_of_the_path);
        if let Some(ampersand) = path.rfind('&').filter(|_| is_in_a_query) {
            position = start_of_the_path + ampersand;
            continue;
        }
        let mut colon = start_of_the_path + path.len();
        let mut piece_start = colon - last_piece(path).len();
        position = groups.get_match().end();
        if !path.contains(SCHEME_END) && is_code_in_a_file(text, piece_start, &colons, &dots) {
            continue;
        }
        loop {
            let value = &text[position..];
            if is_a_password(&text[piece_start..colon], &text[colon..], value) {
                let start = position;
                let value = if is_in_a_query {
                    value_before_the_next_parameter(value)
                } else {
                    value
                };
                position += until_the_end_of_a_password(value).len();
                secrets.push(Secret {
                    range: start..position,
                    kind: SecretKind::LooksLikeACredential,
                    certainty: Certainty::OnlyIfANameLeaves,
                });
                break;
            }
            let Some(groups) = PIECE_BEFORE_A_COLON.captures(value) else {
                break;
            };
            let piece = &groups[1];
            if let Some(ampersand) = piece.rfind('&').filter(|_| is_in_a_query) {
                position += ampersand;
                break;
            }
            colon = position + piece.len();
            if piece.contains('/') {
                piece_start = colon - last_piece(piece).len();
            }
            position += groups.get_match().end();
        }
    }
    secrets
}

fn positions_of(sign: char, text: &str) -> Vec<usize> {
    text.match_indices(sign)
        .map(|(position, _)| position)
        .collect()
}

fn is_code_in_a_file(text: &str, start: usize, colons: &[usize], dots: &[usize]) -> bool {
    first_from(colons, start)
        .and_then(|colon| last_before(dots, colon))
        .is_some_and(|dot| dot >= start && CODE_IN_A_FILE.is_match(&text[dot..]))
}

struct Queries {
    starts_and_ends: Vec<(usize, bool)>,
}

impl Queries {
    fn of(text: &str) -> Self {
        let starts_and_ends = QUERY_OR_ANOTHER_TEXT
            .find_iter(text)
            .map(|sign| (sign.start(), sign.as_str() == "?"))
            .collect();
        Self { starts_and_ends }
    }

    fn contain(&self, position: usize) -> bool {
        let signs_before = self
            .starts_and_ends
            .partition_point(|(sign, _)| *sign < position);
        signs_before
            .checked_sub(1)
            .is_some_and(|last| self.starts_and_ends[last].1)
    }
}

fn value_before_the_next_parameter(value: &str) -> &str {
    &value[..NEXT_PARAMETER
        .find(value)
        .map_or(value.len(), |parameter| parameter.start())]
}

fn last_piece(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or_default()
}

fn is_a_password(piece: &str, colon_and_value: &str, value: &str) -> bool {
    let is_a_parameter = piece.is_empty() && NAME_OF_A_PARAMETER.is_match(colon_and_value);
    !has_colons_of_its_own(piece)
        && !is_a_parameter
        && !is_a_time(piece, value)
        && !is_a_mac_address(piece, value)
        && !starts_with_a_route(value)
}

pub fn has_colons_of_its_own(text: &str) -> bool {
    starts_with_a_known_name(text, &NAMES_WITH_COLONS_OF_THEIR_OWN)
        || starts_with_a_known_name(text, &NAMES_OF_HASHES)
}

pub fn starts_with_a_route(text: &str) -> bool {
    let (name, rest) = text.split_at(length_of_a_name(text));
    let mut after_the_name = rest.chars();
    let sign = after_the_name.next();
    let next = after_the_name.as_str();
    let next_name = &next[..length_of_a_name(next)];
    let is_clear = CLEAR_NAME.is_match(&decoded(name));
    is_a_name(name)
        && match sign {
            None | Some(':' | '%') => true,
            Some('/') => is_clear || is_a_name(next_name),
            Some('?') => PARAMETERS.is_match(next),
            Some('#') => is_a_name(next_name) && !next_name.contains(is_a_digit),
            Some(',' | ';' | '|') => {
                is_clear && (is_a_name(next_name) || DATE_OR_SIGNS.is_match(next_name))
            }
            Some('&' | '=') => false,
            Some(sign) if CLOSING_SIGNS.contains(sign) => !next.starts_with(char::is_alphanumeric),
            Some('<') => next.is_empty() || next.starts_with('/'),
            Some('>') => next.is_empty() || next.starts_with('<'),
            Some(_) => true,
        }
}

pub fn is_a_name(text: &str) -> bool {
    let text = decoded(text);
    text.is_empty() || NUMBER_OR_VERSION.is_match(&text) || WORDS.is_match(&text)
}

fn is_a_digit(character: char) -> bool {
    character.is_ascii_digit()
}

fn length_of_a_name(text: &str) -> usize {
    text.char_indices()
        .find(|(position, character)| {
            character.is_whitespace()
                || ENDS_OF_A_NAME.contains(*character)
                || (*character == '%'
                    && ENCODED_COLONS
                        .iter()
                        .any(|colon| text[*position..].starts_with(colon)))
        })
        .map_or(text.len(), |(position, _)| position)
}

fn decoded(text: &str) -> Cow<'_, str> {
    percent_decode_str(text).decode_utf8_lossy()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn found(text: &str) -> Vec<&str> {
        passwords_in_paths(text)
            .into_iter()
            .map(|secret| &text[secret.range])
            .collect()
    }

    #[test]
    fn an_accent_apart_from_its_letter_is_part_of_the_extension() {
        for text in [
            "/painel/1.situac\u{327}a\u{303}o:campo=/Relatorio2",
            "/painel/2.introduc\u{327}a\u{303}o:12:link=/Relatorio2",
        ] {
            assert_eq!(found(text), Vec::<&str>::new(), "{text}");
        }
    }

    #[test]
    fn a_colon_before_the_extension_is_not_code_in_a_file() {
        assert_eq!(found("/:Ab1.php:12:x=1"), ["Ab1.php:12:x=1"]);
        assert_eq!(found("/a.php:12:x=1"), Vec::<&str>::new());
    }

    #[test]
    fn a_huge_path_with_encoded_colons_is_read_only_once() {
        assert_eq!(
            found(&("/".to_owned() + &"a%3Ab%3A".repeat(50_000))).len(),
            0
        );
        assert_eq!(found(&"/a%3AAbc1 ".repeat(50_000)).len(), 50_000);
    }

    #[test]
    fn what_has_no_shape_of_a_route_after_a_colon_is_a_password() {
        for (text, expected) in [
            ("https://l.br/a::Abc1", "Abc1"),
            ("https://l.br/a/maria:Abc1", "Abc1"),
            ("https://l.br/maria:Abc1/xyz", "Abc1/xyz"),
            ("https://l.br/a:abc#1", "abc#1"),
            ("https://l.br/a:abc?1x", "abc?1x"),
            ("https://l.br/a:ab,1x", "ab,1x"),
            ("https://l.br/a:abc&b=1", "abc&b=1"),
            ("https://l.br/a:abc,1xY", "abc,1xY"),
            ("https://l.br/a:a/1xY", "a/1xY"),
            ("https://l.br/a:abc)1x", "abc)1x"),
            ("https://l.br/a:b:c1d", "c1d"),
            ("http://[::1]:8080/a:Abc1", "Abc1"),
            ("ftp://l.br/a:Abc1", "Abc1"),
            ("l.br/a::Abc1", "Abc1"),
            ("l.br:8443/a/maria:Abc1", "Abc1"),
            ("/a:Abc1", "Abc1"),
            ("//l.br/a:Abc1", "Abc1"),
            ("LOGIN_URL=/a/maria:Abc1", "Abc1"),
            ("https://l.br/a%3A%3AAbc1", "Abc1"),
            ("https://l.br/a/maria%3aAbc1", "Abc1"),
            ("https://l.br/a%3Amaria%3AAbc1", "Abc1"),
            ("https://l.br/a:abc<1x", "abc"),
            ("https://l.br/a:abc>1x", "abc"),
            ("intranet/a::Abc1", "Abc1"),
            ("intranet/a:LOJA/maria:Abc1", "Abc1"),
            ("maria:/a:Abc1", "Abc1"),
            ("12:maria:/login.php:Abc1", "Abc1"),
            ("maria: https://l.br/a:Abc1 ok", "Abc1"),
            ("\"https://l.br/a:Abc1\",200", "Abc1"),
            ("https://l.br/a:Abc1,https://l.br/b", "Abc1"),
            ("https://l.br/web/https://l.br/a:Abc1", "Abc1"),
        ] {
            assert_eq!(found(text), [expected], "{text}");
        }
    }

    #[test]
    fn a_route_with_a_colon_is_not_a_password() {
        for text in [
            "https://l.br/pedidos:cancelar",
            "https://l.br/pedidos%3Acancelar/1a",
            "https://l.br/pedidos:cancelarTodos?id=1",
            "https://l.br/pedidos:cancelar#topo",
            "https://l.br/pedidos:cancelar/1a",
            "https://l.br/pedidos:cancelar,200,ok",
            "https://l.br/pedidos:cancelar#topo;2026",
            "https://l.br/pedidos:cancelar;2026-12-29T10:20:30Z;\"Ok\"",
            "https://l.br/pedidos:cancelar,10.0.0.5:8080,ok",
            "https://l.br/a:b/c",
            "(https://l.br/pedidos:cancelar).",
            "<loc>https://l.br/pedidos:cancelar</loc>",
            "https://l.br/wiki/Usuario:Maria_Silva",
            "https://l.br/wiki/Usu%C3%A1rio:Jo%C3%A3o",
            "https://l.br/npm:@app/ui",
            "https://l.br/a/:w:/b",
            "https://l.br/a/:clienteId/b/:id_2/c",
            "https://l.br/contas:signInComSenha?chave=1",
            "https://l.br/relatorios:exportarCSV",
            "https://l.br/feed/urn:li:post:a1b/c",
            "https://l.br/app/sha256:3f2b8c1e9d4a/tags",
            "https://l.br/a/712020:3f2b8c1e-9d4a-4f6b-8c2d-1a2b3c4d5e6f/b",
            "https://l.br/a/https%3A%2F%2Fl.br%2Fa1",
            "https://l.br/app:3.12-slim-bookworm/a",
            "https://l.br/app:1.2.3-SNAPSHOT",
            "https://l.br/app:v1beta1",
            "https://l.br/2026-12-29T10:20Z/a",
            "/api/:id/itens/:numero",
            "https://l.br/a/App::Modelo::Pedido.html",
            "https://l.br/app.js:120:15",
            "https://l.br/app:1.2.3",
            "https://l.br/app:18-alpine",
            "https://l.br/2026-12-29T10:20:30.123-03:00/a",
            "https://l.br/a/00:1a:2b:3c:4d:5e/b",
            "https://l.br/arn:aws:lambda:us-east-1:1:function:a",
            "https://l.br/web/https://l.br/a",
            "https://l.br/a?b=c:d1",
            "https://l.br/a#b:c1",
            "https://ana:Abc1@l.br/a",
            "http://ana:Abc1@l.br:21/a;b",
            "/var/www/app.js:120:a2='/api/v1'",
            "web/app.js:a2(\"/api/v1\")",
            "etc/app.cnf:12:url=l.br/a1",
            "etc/app.cnf:12:5:url=l.br/a1",
            "etc/app.cnf:url=https://l.br/a1",
            "l.br:8443",
            "maria:/a",
            "maria:Abc1",
        ] {
            assert_eq!(found(text), Vec::<&str>::new(), "{text}");
        }
    }
}
