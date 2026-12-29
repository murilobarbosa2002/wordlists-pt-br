use std::sync::LazyLock;

use regex::Regex;

use crate::url_terms::URL_START;

const PARTS_OF_AN_ADDRESS: [char; 2] = ['/', '?'];
const SESSION: &str = ";jsessionid=";
const SYMBOLS_IN_A_SITE: &str = "-_.~:[]";
const SYMBOLS_IN_A_NAME: &str = "-_.~";
const QUOTES_AND_TAGS: &str = "\"`<>\\";
const ENDS_OF_A_WHOLE_NAME: &str = "&,;|:#)]}\"`<>\\";
const PUNCTUATION_AFTER_A_VALUE: &str = "'),]}.;:!?*";
const SIGNS_BEFORE_A_QUOTED_TEXT: &str = "([{,;:=+>";
const NEVER_FIRST_IN_A_QUOTED_VALUE: &str = "'),]};:+/";
const QUOTES: [char; 2] = ['"', '\''];
const OPENINGS_OF_JSON: [char; 4] = ['{', '[', '"', '\''];
const BEFORE_A_TEXT_OF_JSON: [char; 5] = [':', ',', '{', '[', '('];

static VALUE_START: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(&format!(r"(?i)([\w.:-]+)={URL_START}")).unwrap());
static WHOLE_VALUE: LazyLock<Regex> = LazyLock::new(|| {
    let end = format!(r"\s{}", regex::escape(QUOTES_AND_TAGS));
    let not_first = regex::escape(NEVER_FIRST_IN_A_QUOTED_VALUE);
    Regex::new(&format!(
        r#"(?i)=({URL_START}(?:="[^{end}{not_first}]|[^{end}])*)"#
    ))
    .unwrap()
});
static HTML_ENTITY: LazyLock<Regex> =
    LazyLock::new(|| Regex::new("^&(?:#[0-9A-Za-z]+|[A-Za-z][0-9A-Za-z]*);").unwrap());
static LOGIN: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"^[^\s"`<>\\/?&,;|=@]*@"#).unwrap());

#[derive(Clone, Copy, PartialEq, Eq)]
enum Part {
    Site,
    Path,
    Session,
    Query,
}

pub fn urls_in_values(line: &str) -> Vec<&str> {
    line.split_whitespace().flat_map(urls_in_a_word).collect()
}

pub struct WholeValue<'a> {
    pub text: &'a str,
    pub until_the_quote: &'a str,
}

pub fn whole_values(line: &str) -> impl Iterator<Item = WholeValue<'_>> {
    let mut read_until = 0;
    let mut is_in_quotes = false;
    WHOLE_VALUE.captures_iter(line).filter_map(move |groups| {
        let value = groups.get(1)?;
        if let Some(quote) = line[read_until..value.start()].rfind('\'') {
            is_in_quotes = opens_a_text(&line[..read_until + quote]);
        }
        read_until = value.start();
        let text = value.as_str();
        let end = text.find('\'').filter(|_| is_in_quotes);
        Some(WholeValue {
            text: without_punctuation(text),
            until_the_quote: without_punctuation(&text[..end.unwrap_or(text.len())]),
        })
    })
}

fn opens_a_text(before_the_quote: &str) -> bool {
    before_the_quote
        .chars()
        .next_back()
        .is_none_or(|character| {
            character.is_whitespace() || SIGNS_BEFORE_A_QUOTED_TEXT.contains(character)
        })
}

fn without_punctuation(value: &str) -> &str {
    value.trim_end_matches(|end| PUNCTUATION_AFTER_A_VALUE.contains(end))
}

fn open_quote_in(before: &str) -> Option<char> {
    before
        .rfind('\'')
        .filter(|quote| !before[..*quote].ends_with(char::is_alphanumeric))
        .map(|_| '\'')
}

fn urls_in_a_word(word: &str) -> Vec<&str> {
    let is_json = word.starts_with(OPENINGS_OF_JSON);
    let mut urls = Vec::new();
    let mut position = 0;
    let mut is_in_an_address = false;
    while let Some(groups) = VALUE_START.captures_at(word, position) {
        let (name, start) = (&groups[1], groups.get_match());
        let before = &word[position..start.start()];
        let text = last_text_of_json(before).filter(|_| is_json);
        is_in_an_address = (is_in_an_address && text.is_none())
            || text.unwrap_or(before).contains(PARTS_OF_AN_ADDRESS);
        position = start.end();
        if is_in_an_address {
            continue;
        }
        position += length_of_the_address(&word[start.end()..], before);
        if start.start() > 0 || !name.chars().all(is_in_an_attribute) {
            urls.push(&word[start.start() + name.len() + 1..position]);
        }
    }
    urls
}

fn last_text_of_json(before: &str) -> Option<&str> {
    let quote = before.rfind(QUOTES)?;
    before[..quote]
        .ends_with(BEFORE_A_TEXT_OF_JSON)
        .then(|| &before[quote + 1..])
}

fn is_in_an_attribute(character: char) -> bool {
    character.is_alphanumeric() || character == '_'
}

fn length_of_the_address(text: &str, before: &str) -> usize {
    let closing_quote = open_quote_in(before);
    let mut skipped = LOGIN.find(text).map_or(0, |login| login.end());
    let mut part = Part::Site;
    let mut name_start = 0;
    let mut open_pairs = 0_usize;
    for (position, character) in text.char_indices() {
        let is_the_end = match (part, character) {
            _ if Some(character) == closing_quote => true,
            _ if position < skipped => false,
            (_, '?') => {
                part = Part::Query;
                false
            }
            (Part::Site | Part::Path, '/') => {
                part = Part::Path;
                name_start = position;
                false
            }
            (Part::Path, ';') if starts_with_a_session(&text[position..]) => {
                part = Part::Session;
                skipped = position + SESSION.len();
                false
            }
            (Part::Path, '%') => !is_a_letter_of_a_name(&text[position..]),
            (Part::Site, _) => !is_one_of(character, SYMBOLS_IN_A_SITE),
            (Part::Path | Part::Session, _) => !is_one_of(character, SYMBOLS_IN_A_NAME),
            (Part::Query, '(' | '[' | '{') => {
                open_pairs += 1;
                false
            }
            (Part::Query, ')' | ']' | '}') if open_pairs > 0 => {
                open_pairs -= 1;
                false
            }
            (Part::Query, ')' | ']' | '}') => true,
            (Part::Query, _) => QUOTES_AND_TAGS.contains(character),
        };
        if is_the_end {
            let has_a_whole_name = part != Part::Path
                || Some(character) == closing_quote
                || (ENDS_OF_A_WHOLE_NAME.contains(character)
                    && !HTML_ENTITY.is_match(&text[position..]));
            return if has_a_whole_name {
                position
            } else {
                name_start
            };
        }
    }
    text.len()
}

fn is_one_of(character: char, symbols: &str) -> bool {
    character.is_alphanumeric() || symbols.contains(character)
}

fn starts_with_a_session(text: &str) -> bool {
    text.get(..SESSION.len())
        .is_some_and(|start| start.eq_ignore_ascii_case(SESSION))
}

fn is_a_letter_of_a_name(encoded: &str) -> bool {
    encoded
        .get(1..3)
        .and_then(|digits| u8::from_str_radix(digits, 16).ok())
        .is_some_and(|byte| !byte.is_ascii() || is_one_of(char::from(byte), SYMBOLS_IN_A_NAME))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_value_ends_where_the_next_field_starts() {
        for (line, expected) in [
            ("x h.url=https://l.br/a", "https://l.br/a"),
            ("x h.url=https://l.br/a,b=1", "https://l.br/a"),
            ("x h.url=https://l.br/a:b=1", "https://l.br/a"),
            ("x h.url=https://l.br/a:b=1:c:2", "https://l.br/a"),
            ("x h.url=https://l.br/a:maria:Abc123", "https://l.br/a"),
            ("x h.url=https://l.br/a#b", "https://l.br/a"),
            ("x h.url=https://l.br/a/b%26c=1/d", "https://l.br/a"),
            ("x h.url=https://l.br/a/b!c/d", "https://l.br/a"),
            ("x h.url=https://l.br/a/YW5h==/b", "https://l.br/a"),
            ("x h.url=https://l.br/a/ana&#64;l.br/b", "https://l.br/a"),
            ("x h.url=https://l.br/a/Concei&ccedil;a/b", "https://l.br/a"),
            ("x h.url=https://l.br/a/b*c/d", "https://l.br/a"),
            ("x h.url=https://l.br/a/ana@l.br/b", "https://l.br/a"),
            ("x h.url=https://l.br/a/ana%40l.br/b", "https://l.br/a"),
            ("x h.url=https://l.br/a/Ana%20Lima/b", "https://l.br/a"),
            ("x h.url=https://l.br/a/b'c/d", "https://l.br/a"),
            ("x h.url=https://l.br,b=c@d/e", "https://l.br"),
            ("x h.url=https://l.br%2Cb/c", "https://l.br"),
            ("x h.url=https://l.br=b=c/d", "https://l.br"),
            ("x h.url=https://l.br/a?b=1,2", "https://l.br/a?b=1,2"),
            (
                "x h.url=https://l.br/a?b=d'e&f=1",
                "https://l.br/a?b=d'e&f=1",
            ),
            ("'h.url=https://l.br/a?b=1','c'", "https://l.br/a?b=1"),
            ("'0;url=https://l.br/a'/>", "https://l.br/a"),
            ("(url=https://l.br/a?b[c]=1)", "https://l.br/a?b[c]=1"),
            ("(url=https://l.br/a)", "https://l.br/a"),
            ("x h.url=https://l.br/%C3%A7/b", "https://l.br/%C3%A7/b"),
            ("x h.url=https://l.br:8443/a", "https://l.br:8443/a"),
            ("x h.url=https://ana:Abc@l.br/a", "https://ana:Abc@l.br/a"),
            (
                "x h.url=https://l.br/a;jsessionid=9?b=1",
                "https://l.br/a;jsessionid=9?b=1",
            ),
            (
                "x h.url=https://l.br/a;jsessionid=9:b=c/d",
                "https://l.br/a;jsessionid=9",
            ),
            (
                "x h.url=https://l.br/a;jsessionid=9/d",
                "https://l.br/a;jsessionid=9",
            ),
        ] {
            assert_eq!(urls_in_values(line), [expected], "{line}");
        }
    }

    #[test]
    fn a_url_inside_another_address_is_not_a_value() {
        for line in [
            "/a?b-c=https://l.br/d",
            "l.br/a/b-c=https://l.br/d",
            "https://l.br/a;b-c=https://l.br/d",
            "/a?b='c'&d-e=https://l.br/f",
            "/a?b-c=https://l.br/d&e-f=https://l.br/g",
            "/a?b-c=https://l.br&d-e=https://l.br/f",
            "/a?b={\"c\":\"d-e=https://l.br/f\"}",
            "/a?b=\"c-d=https://l.br/e\"",
            "url=https://l.br/a",
            "https://l.br/a",
            "a==https://l.br/b",
        ] {
            assert_eq!(urls_in_values(line), Vec::<&str>::new(), "{line}");
        }
    }

    #[test]
    fn every_value_of_a_line_is_read() {
        for line in [
            "a-b=https://l.br/1 c-d=https://l.br/2",
            "a-b=https://l.br/1,c-d=https://l.br/2",
            "['a=https://l.br/1','b=https://l.br/2']",
            r#"{"a":"/x?y=1","b":"c=https://l.br/1?z=1","d":"e=https://l.br/2"}"#,
        ] {
            let urls = urls_in_values(line);
            assert_eq!(urls.len(), 2, "{line}");
            assert!(urls[0].starts_with("https://l.br/1"), "{line}");
            assert_eq!(urls[1], "https://l.br/2", "{line}");
        }
    }

    #[test]
    fn each_character_of_a_long_word_is_read_once() {
        for piece in [
            "'h.url=https://l.br/a?b=1',",
            "(url=https://l.br/a)",
            "h.url=https://l.br/a:",
            "a-b=https://l.br/a&",
        ] {
            let word = format!("({}", piece.repeat(5_000));
            assert_eq!(urls_in_values(&word).len(), 5_000, "{piece}");
        }
        for field in [",a=b", ",ana@l.br", "!"] {
            let word = format!("h.url=https://l.br{}@l.br", field.repeat(50_000));
            assert_eq!(urls_in_values(&word).len(), 1, "{field}");
        }
    }

    #[test]
    fn a_whole_value_also_ends_in_the_quote_opened_before_it() {
        for (line, expected) in [
            ("a('b=https://l.br/c',{d:'e'})", "https://l.br/c"),
            ("a='b=https://l.br/c',d='e'", "https://l.br/c"),
            ("'b=https://l.br/c',d", "https://l.br/c"),
            ("a 'b=https://l.br/c',d", "https://l.br/c"),
            ("a(b=https://l.br/c'd,e)", "https://l.br/c'd,e"),
            ("d'agua b=https://l.br/c'd", "https://l.br/c'd"),
            ("a='-' b=https://l.br/c,d='e'f", "https://l.br/c,d='e'f"),
            ("a='' b=https://l.br/c,d='e'f", "https://l.br/c,d='e'f"),
            ("a='b /' c=https://l.br/d,e='f'g", "https://l.br/d,e='f'g"),
        ] {
            let found: Vec<&str> = whole_values(line)
                .map(|value| value.until_the_quote)
                .collect();
            assert_eq!(found, [expected], "{line}");
        }
        for sign in ["(", "[", "{", ",", ";", ":", "=", "+", ">", " "] {
            let line = format!("a{sign}'b=https://l.br/c',d");
            let found: Vec<&str> = whole_values(&line)
                .map(|value| value.until_the_quote)
                .collect();
            assert_eq!(found, ["https://l.br/c"], "{line}");
        }
        let line = "'b=https://l.br/c d=https://l.br/e',f g=https://l.br/h'i";
        let found: Vec<(&str, &str)> = whole_values(line)
            .map(|value| (value.text, value.until_the_quote))
            .collect();
        assert_eq!(
            found,
            [
                ("https://l.br/c", "https://l.br/c"),
                ("https://l.br/e',f", "https://l.br/e"),
                ("https://l.br/h'i", "https://l.br/h'i"),
            ]
        );
    }

    #[test]
    fn a_whole_value_has_every_field_and_no_punctuation_at_the_end() {
        for (line, expected) in [
            (
                "x h.url=https://l.br/a,senha=Abc x",
                "https://l.br/a,senha=Abc",
            ),
            (
                "x h.url=https://l.br/a,senha=\"Abc\"",
                "https://l.br/a,senha=\"Abc",
            ),
            ("x h.url=https://l.br/a?senha=***", "https://l.br/a?senha="),
            ("'h.url=https://l.br/a?senha='", "https://l.br/a?senha="),
            (
                "{\"m\":\"u=https://l.br/a?senha=\",\"b\":1}",
                "https://l.br/a?senha=",
            ),
            ("\"0;url=https://l.br/a?senha=\">", "https://l.br/a?senha="),
        ] {
            assert_eq!(
                whole_values(line)
                    .map(|value| value.text)
                    .collect::<Vec<_>>(),
                [expected],
                "{line}"
            );
        }
    }
}
