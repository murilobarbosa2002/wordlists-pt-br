use std::ops::Range;
use std::sync::LazyLock;

use regex::Regex;

use crate::target::urls::{REQUEST_METHODS, starts_with_a_scheme};
use crate::url_terms::URL_START;

pub const QUOTES: [char; 2] = ['"', '\''];
const SIGNS_BEFORE_A_NAME: &str = "?&=\"'<>;,|";
const SIGNS_BEFORE_A_FIELD: &str = "&;,|";
const SIGNS_AFTER_A_VALUE: &str = "&\"'`<>";
const SIGNS_AFTER_AN_EMPTY_VALUE: &str = ";,|)]}";
const SIGNS_AFTER_A_QUOTED_TEXT: &str = "&\"'|`<>,;:.#\\)]}";
const BETWEEN_COLUMNS: &str = r#"["']?\s*[;,|]{1,2}\s*["']?"#;
const NAME: &str = r"(?:[\w.\[\]-]|%[[:xdigit:]]{2})+=";

static METHOD: LazyLock<String> = LazyLock::new(|| format!("(?:{})", REQUEST_METHODS.join("|")));
static REQUEST: LazyLock<String> =
    LazyLock::new(|| format!(r#"{}(?:\s+["']?|{BETWEEN_COLUMNS})/"#, *METHOD));
static NEXT_FIELD: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(&format!(
        r#"^[{SIGNS_BEFORE_A_FIELD}](?:{NAME}|(?i:{URL_START})|["']?{})"#,
        *REQUEST
    ))
    .unwrap()
});
static WHAT_FOLLOWS_AN_EMPTY_VALUE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(&format!(
        r#"^(?:{NAME}["']?(?i:{URL_START})|["']?{})"#,
        *REQUEST
    ))
    .unwrap()
});
static REQUEST_AFTER_SIGNS: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(&format!(
        r"^[^\w\s/][^\w\s/{SIGNS_BEFORE_A_FIELD}]?{}",
        *REQUEST
    ))
    .unwrap()
});
static REQUEST_IN_THE_SAME_WORD: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(&format!(
        r"^[^\w\s/{SIGNS_AFTER_A_VALUE}]?[^\w\s/{SIGNS_BEFORE_A_FIELD}{SIGNS_AFTER_A_VALUE}]{}",
        *REQUEST
    ))
    .unwrap()
});
static REQUEST_IN_COLUMNS: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(&format!(
        r#"^[;,|]{}(?:\s+["']|{BETWEEN_COLUMNS})/"#,
        *METHOD
    ))
    .unwrap()
});
static ADDRESS: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(&format!(r"(?i:{URL_START})|\b{}", *REQUEST)).unwrap());
static OTHER_PARAMETER: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"&[\w.\[\]$:%-]+=").unwrap());

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Place {
    OnlyFieldOfTheLine,
    Parameter,
    MiddleOfTheLine,
}

pub fn place_after(before_the_name: &str) -> Place {
    let before_the_whole_name = before_the_name.trim_end_matches(|character: char| {
        !character.is_whitespace() && !SIGNS_BEFORE_A_NAME.contains(character)
    });
    if before_the_whole_name.ends_with(['?', '&']) {
        Place::Parameter
    } else {
        Place::MiddleOfTheLine
    }
}

pub fn value_of_a_field(rest: &str, place: Place) -> Range<usize> {
    if WHAT_FOLLOWS_AN_EMPTY_VALUE.is_match(rest) {
        return 0..0;
    }
    let Some(quote) = rest.chars().next().filter(|first| QUOTES.contains(first)) else {
        return 0..end_without_quotes(rest, place);
    };
    let inside = &rest[1..];
    let closing = inside.find(quote);
    if place == Place::Parameter && is_a_probe(quote, inside, closing) {
        1..1 + end_without_quotes(inside, place)
    } else {
        let end = closing.map_or(rest.len(), |closing| closing + 2);
        let next_to_the_quote = end + usize::from(rest[end..].starts_with('/'));
        0..end_before_an_address(&rest[..next_to_the_quote]).min(end)
    }
}

pub fn is_glued_to_a_request(value: &str, after_the_value: &str) -> bool {
    let can_be_empty = value.starts_with(|sign| SIGNS_AFTER_AN_EMPTY_VALUE.contains(sign));
    let is_in_the_same_word = !can_be_empty && REQUEST_IN_THE_SAME_WORD.is_match(after_the_value);
    let is_in_the_next_column =
        !is_a_column(value, after_the_value) && REQUEST_IN_COLUMNS.is_match(after_the_value);
    !value.starts_with(QUOTES) && (is_in_the_same_word || is_in_the_next_column)
}

fn is_a_column(value: &str, after_the_value: &str) -> bool {
    let mut signs = value.chars();
    let (Some(first), second) = (signs.next(), signs.next()) else {
        return false;
    };
    if SIGNS_BEFORE_A_FIELD.contains(first) {
        after_the_value.starts_with(first)
    } else {
        SIGNS_AFTER_AN_EMPTY_VALUE.contains(first) && !second.is_some_and(char::is_alphanumeric)
    }
}

fn is_a_probe(quote: char, inside: &str, closing: Option<usize>) -> bool {
    let quoted = &inside[..closing.unwrap_or(inside.len())];
    let end = end_before_an_address(quoted);
    let is_a_password = inside.starts_with(char::is_alphanumeric)
        && closing
            .filter(|closing| end == *closing)
            .is_some_and(|closing| can_follow_a_quoted_text(quote, &inside[closing + 1..]));
    OTHER_PARAMETER.is_match(&quoted[..end]) && !is_a_password
}

fn can_follow_a_quoted_text(quote: char, after: &str) -> bool {
    let closes_a_probe = after.starts_with("||") || (quote == '\'' && after.starts_with(quote));
    !closes_a_probe
        && after.chars().next().is_none_or(|character| {
            character.is_whitespace() || SIGNS_AFTER_A_QUOTED_TEXT.contains(character)
        })
}

fn end_before_an_address(text: &str) -> usize {
    ADDRESS
        .find(text)
        .map_or(text.len(), |address| address.start())
}

fn end_without_quotes(text: &str, place: Place) -> usize {
    text.char_indices()
        .find_map(|(position, character)| {
            let is_the_end = character.is_whitespace()
                || (place != Place::OnlyFieldOfTheLine && SIGNS_AFTER_A_VALUE.contains(character))
                || NEXT_FIELD.is_match(&text[position..])
                || REQUEST_AFTER_SIGNS.is_match(&text[position..])
                || starts_with_a_scheme(&text[position..]);
            is_the_end.then_some(position)
        })
        .unwrap_or(text.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn value_in(line: &str) -> &str {
        let start = line.find("senha=").unwrap();
        let rest = &line[start + "senha=".len()..];
        let place = if start == 0 {
            Place::OnlyFieldOfTheLine
        } else {
            place_after(&line[..start])
        };
        &rest[value_of_a_field(rest, place)]
    }

    #[test]
    fn a_name_after_a_question_mark_or_an_ampersand_is_a_parameter() {
        for (before, place) in [
            ("?", Place::Parameter),
            ("?a=1&", Place::Parameter),
            ("?a=1&b$c:", Place::Parameter),
            ("?a=1", Place::MiddleOfTheLine),
            ("?a ", Place::MiddleOfTheLine),
            ("?a\"", Place::MiddleOfTheLine),
            ("?a'", Place::MiddleOfTheLine),
            ("?a<", Place::MiddleOfTheLine),
            ("?a>", Place::MiddleOfTheLine),
            ("a&b;", Place::MiddleOfTheLine),
            ("a&b,", Place::MiddleOfTheLine),
            ("a&b|", Place::MiddleOfTheLine),
            ("a", Place::MiddleOfTheLine),
        ] {
            assert_eq!(place_after(before), place, "{before}");
        }
    }

    #[test]
    fn a_quoted_value_ends_in_its_quote() {
        for (line, value) in [
            ("senha='Abc&b=1/x' c", "'Abc&b=1/x'"),
            ("senha='#Abc&b=1/x'", "'#Abc&b=1/x'"),
            ("a=1 senha='Abc /x' b=2", "'Abc /x'"),
            ("a=1 senha=' Abc /x' b=2", "' Abc /x'"),
            ("a=1 senha='#Abc&b=1/x' c", "'#Abc&b=1/x'"),
            ("a=1 senha='Abc&b=1/x' c", "'Abc&b=1/x'"),
            ("\"a=1 senha=\"!Abc /x\"\"", "\"!Abc /x\""),
            ("?senha='Abc /x'&b=2", "'Abc /x'"),
            ("?senha='#Abc /x'&b=2", "'#Abc /x'"),
            ("?senha='Abc&b=1/x'", "'Abc&b=1/x'"),
        ] {
            assert_eq!(value_in(line), value, "{line}");
        }
        for sign in [
            "&", "\"", "|", "`", "<", ">", ",", ";", ":", ".", "#", "\\", ")", "]", "}", " ",
        ] {
            let line = format!("?senha='Abc&b=1/x'{sign}c");
            assert_eq!(value_in(&line), "'Abc&b=1/x'", "{line}");
        }
    }

    #[test]
    fn two_single_quotes_in_a_row_belong_to_a_probe() {
        assert_eq!(value_in("?senha='Abc&b=''"), "Abc");
        assert_eq!(value_in("'?senha=\"Abc&b=1\"'"), "\"Abc&b=1\"");
        assert_eq!(value_in("\"?senha=\"Abc&b=1\"\""), "\"Abc&b=1\"");
    }

    #[test]
    fn a_quoted_value_never_reaches_the_next_address() {
        for (line, value) in [
            ("senha='Abc /x", "'Abc /x"),
            ("a=1 senha='Abc&b=1 /x", "'Abc&b=1 /x"),
            ("a=1 senha='Abc /x https://l.br/b", "'Abc /x "),
            ("a=1 senha=', b=https://l.br/c, d=')", "', b="),
            ("a=1 senha='Abc HTTPS://l.br/b", "'Abc "),
            ("a=1 senha='-- POST /b", "'-- "),
            ("a=1 senha=' [POST /b] 200", "' ["),
            ("a=1 senha='\tPOST\t/b\t200", "'\t"),
            ("a=1 senha=\" | POST | /b | 200", "\" | "),
            ("a=1 senha=\"|POST|/b|200", "\"|"),
            ("a=1 senha=\" | 200 | POST | \"/b\"", "\" | 200 | "),
            ("a=1 senha=\" | POST      \"/b\"", "\" | "),
            ("a=1 senha='x'/b", "'x'"),
            ("a=1 senha='Abc post /b", "'Abc post /b"),
            ("a=1 senha=' + \"Abc /x\"", "' + \"Abc /x\""),
            ("?senha=' HTTP/1.1", "' HTTP/1.1"),
            ("?senha='#Abc /x", "'#Abc /x"),
            ("'a=1&senha=' https://l.br/b -H 'c: 1'", "' "),
            ("?senha='Abc https://l.br/b?c='", "'Abc "),
            ("?senha='Abc /x", "'Abc /x"),
            ("?senha='Abc /x https://l.br/b?c=1&d=2", "'Abc /x "),
        ] {
            assert_eq!(value_in(line), value, "{line}");
        }
    }

    #[test]
    fn a_quote_sent_in_a_parameter_does_not_start_a_text() {
        for (line, value) in [
            ("?senha='&b=1", ""),
            ("?senha='&b=1'", ""),
            ("?a=1&senha='--&b=1", "--"),
            ("?a$b$senha='&b=1", ""),
            ("?a%24senha='&b=1", ""),
            ("&a:senha='&b=1", ""),
            ("?senha='&a%5Bb%5D='&c=1", ""),
            ("?senha='&a$b='", ""),
            ("?senha='&a:b='", ""),
            ("?senha='Abc/x&b=2", "Abc/x"),
            ("?senha='Abc&b=1&c='2", "Abc"),
            ("?senha='Abc&b=1&c='||", "Abc"),
            ("?senha='Abc&b=1 https://l.br/c?d='", "Abc"),
            ("?senha='&a[b]='", ""),
            ("?senha='&a-b='", ""),
            ("?senha='&a.b='", ""),
        ] {
            assert_eq!(value_in(line), value, "{line}");
        }
    }

    #[test]
    fn a_value_ends_before_the_next_field_or_address() {
        for (line, value) in [
            ("senha=Abc/x y", "Abc/x"),
            ("senha=Abc'x\"y", "Abc'x\"y"),
            ("senha=Abc;b=1", "Abc"),
            ("senha=Abc;b", "Abc;b"),
            ("senha=Abc&a%5Bb%5D=1", "Abc"),
            ("senha=Abc&a%b=1", "Abc&a%b=1"),
            ("senha=Abc|GET /b", "Abc"),
            ("senha=Abc,\"GET /b\"", "Abc"),
            ("senha=Abc;GET\t/b", "Abc"),
            ("senha=Abc|GET|/b|200", "Abc"),
            ("senha=Abc;GET;/b", "Abc"),
            ("senha=Abc,GET,/b", "Abc"),
            ("senha=Abc,\"GET\",\"/b\"", "Abc"),
            ("senha=Abc|GET  |/b", "Abc"),
            ("senha=Abc||GET||/b", "Abc|"),
            ("senha=Abc|GET \"/b\"", "Abc"),
            ("senha=Abc|GET|b", "Abc|GET|b"),
            ("senha=Abc;[GET /b]", "Abc"),
            ("senha=Abc=|GET /b", "Abc="),
            ("senha=Abc==,\"GET /b\"", "Abc=="),
            ("senha=<GET /b>", ""),
            ("a=1 senha=b=GET /b", "b"),
            ("a=1 senha=b=[GET  /b]", "b"),
            ("a=1 senha=(b=GET /b)", "(b"),
            ("a=1 senha=b:GET\t/b", "b"),
            ("a=1 senha=[b][GET /b]", "[b"),
            ("a=1 senha=**[GET /b]**", "*"),
            ("senha=a['b'];c(\"d:https://l.br\")", "a['b'];c(\"d:"),
            ("senha=**https://l.br**", "**"),
            ("senha=**HTTPS://l.br**", "**"),
            ("a=1 senha=Abc'x", "Abc"),
            ("?senha=Abc),[b](https://l.br/b)", "Abc),[b]("),
        ] {
            assert_eq!(value_in(line), value, "{line}");
        }
    }

    #[test]
    fn what_follows_an_empty_value_is_not_the_value() {
        for line in [
            "senha=b=https://l.br/c",
            "senha=b=\"https://l.br/c\"",
            "a=1 senha=GET /b 200",
            "a=1 senha=\"POST /b HTTP/1.1\"",
            "a=1 senha=[POST /b] 200",
            "a=1 senha=(POST /b) 200",
            "a=1 senha=POST\t/b\t200",
            "a=1 senha=POST  /b  200",
            "a=1 senha=\"POST\t/b\"\t200",
            "senha=[POST /b] 200",
            "a=1 senha=|POST|/b|200",
        ] {
            assert_eq!(value_in(line), "", "{line}");
        }
    }

    #[test]
    fn a_value_that_only_looks_like_a_request_is_a_value() {
        for (line, value) in [
            ("a=1 senha=AbcPOST /b", "AbcPOST"),
            ("a=1 senha=Abc_POST /b", "Abc_POST"),
            ("a=1 senha=Abc/POST /b", "Abc/POST"),
            ("a=1 senha=[POST/b] 200", "[POST/b]"),
            ("a=1 senha=[POSTAL /b] 200", "[POSTAL"),
            ("a=1 senha=[post /b] 200", "[post"),
            ("a=1 senha=[POST b] 200", "[POST"),
        ] {
            assert_eq!(value_in(line), value, "{line}");
        }
    }
}
