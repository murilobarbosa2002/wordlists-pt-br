use std::collections::HashMap;
use std::ops::Range;
use std::sync::LazyLock;

use regex::Regex;

use crate::target::grep::text_after_the_file;
use crate::target::urls::{holds_an_address, without_escapes};
use crate::url_terms::URL_START;

const BEGIN: &str = "BEGIN";
const EDGE: &str = "-{4,5} ?(BEGIN|END)(?: |\\+|%20)";
const LINE_BREAK: &str = "\\n";
const LINES_OF_A_PRIVATE_KEY: &str = "Private-Lines: ?[0-9]";
const MOST_LINES_WITHOUT_A_KEY: usize = 10;
const SHORTEST_FULL_LINE: usize = 24;
const SHORTEST_LINE_WITH_A_WORD: usize = 60;
const SHORTEST_LINE_WITHOUT_MARKS: usize = 60;
const WIDTH_OF_PUTTY: usize = 64;
const SHORTEST_LINE_OF_PUTTY: usize = 40;
const LETTERS_PER_GROUP: usize = 4;
const START_OF_A_PUTTY_KEY: &str = "AAAA";
const SHORTEST_WORD: usize = 3;
const SHORTEST_NAME: usize = 8;
const SHORTEST_WORD_INSIDE: usize = 5;
const LETTERS_PER_CHANGE: usize = 3;
const LETTERS_PER_CHANGE_WITH_A_WORD: usize = 4;
const WRITTEN_LINES_PER_KEY_LINE: usize = 3;

static MARK: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(&format!(
        "{EDGE}((?:[A-Za-z0-9 +]|-[A-Za-z0-9]|%20)+?)-{{4,5}}"
    ))
    .unwrap()
});
static PRIVATE_KEY: LazyLock<Regex> =
    LazyLock::new(|| Regex::new("PRIVATE KEY|^OpenVPN .*key").unwrap());
static END_OF_A_KEY: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(&format!("{EDGE}|{LINES_OF_A_PRIVATE_KEY}|(?i:{URL_START})")).unwrap()
});
static BASE64: LazyLock<Regex> = LazyLock::new(|| Regex::new("[A-Za-z0-9+/]+={0,2}").unwrap());

static LINES_OF_PUTTY: LazyLock<Regex> =
    LazyLock::new(|| Regex::new("(Public|Private)-Lines: ?([0-9]{1,5})").unwrap());
static START_OF_A_KEY: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^\+*(?:M[A-I]|b3BlbnNzaC1rZXk)").unwrap());
static WORD: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(&format!("^[A-Z]?[a-z]{{{SHORTEST_WORD},}}$")).unwrap());
static NAME: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(&format!(
        "^(?:[A-Z]?[a-z]{{{SHORTEST_WORD},}}|[A-Za-z]*[A-Z][a-z]{{{SHORTEST_WORD_INSIDE},}})[A-Za-z]*[0-9]{{0,2}}$"
    ))
    .unwrap()
});

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyPart {
    Inside,
    EndWithoutAStart,
    WithoutMarks,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Edge {
    Begin,
    End,
}

#[derive(Clone, Copy)]
enum Contents {
    PrivateKey,
    SomethingPublic,
}

struct Mark {
    edge: Edge,
    contents: Contents,
    range: Range<usize>,
}

struct Block {
    contents: Contents,
    start: usize,
    letters_before: String,
    letters_after: String,
}

#[derive(PartialEq, Eq)]
enum CharacterKind {
    Lowercase,
    Uppercase,
    Digit,
}

pub fn lines_of_keys(text: &str) -> HashMap<usize, KeyPart> {
    let lines: Vec<&str> = text.lines().collect();
    let mut parts = HashMap::new();
    let mut open: Option<Block> = None;
    let mut after_the_last_mark = 0;
    for (index, line) in lines.iter().enumerate() {
        let putty = lines_of_putty(&lines, index).into_iter();
        parts.extend(putty.map(|index| (index, KeyPart::Inside)));
        let marks: Vec<Mark> = marks_in(line).collect();
        let (Some(first), Some(last)) = (marks.first(), marks.last()) else {
            continue;
        };
        let body = match (open, first.edge) {
            (Some(block), Edge::End) => match block.contents {
                Contents::PrivateKey => lines_of_a_whole_key(&lines, &block, index),
                Contents::SomethingPublic => {
                    lines_of_a_key(&lines[..index], &block, MOST_LINES_WITHOUT_A_KEY)
                }
            },
            (Some(block), Edge::Begin) => {
                lines_of_a_key(&lines[..index], &block, MOST_LINES_WITHOUT_A_KEY)
            }
            (None, Edge::End) => {
                let body = lines_before_an_end(
                    &lines[..index],
                    &Block::around(line, first, after_the_last_mark),
                );
                match first.contents {
                    Contents::PrivateKey if !body.is_empty() => {
                        parts.insert(index, KeyPart::EndWithoutAStart);
                    }
                    Contents::PrivateKey | Contents::SomethingPublic => {}
                }
                body
            }
            (None, Edge::Begin) => Vec::new(),
        };
        parts.extend(body.into_iter().map(|index| (index, KeyPart::Inside)));
        after_the_last_mark = index + 1;
        open = match last.edge {
            Edge::Begin => Some(Block::around(line, last, index + 1)),
            Edge::End => None,
        };
    }
    if let Some(block) = open {
        let body = lines_of_a_key(&lines, &block, MOST_LINES_WITHOUT_A_KEY);
        parts.extend(body.into_iter().map(|index| (index, KeyPart::Inside)));
    }
    let loose = lines_without_marks(&lines, &parts);
    parts.extend(
        loose
            .into_iter()
            .map(|index| (index, KeyPart::WithoutMarks)),
    );
    parts
}

pub fn private_keys_in(text: &str) -> Vec<Range<usize>> {
    marks_in(text)
        .chain(putty_marks_in(text).map(|(mark, _)| mark))
        .filter_map(|mark| match (mark.edge, mark.contents) {
            (Edge::Begin, Contents::PrivateKey) => {
                let end = END_OF_A_KEY
                    .find_at(text, mark.range.end)
                    .map_or(text.len(), |end| end.start());
                Some(mark.range.end..end)
            }
            (Edge::Begin, Contents::SomethingPublic) | (Edge::End, _) => None,
        })
        .collect()
}

fn marks_in(line: &str) -> impl Iterator<Item = Mark> {
    MARK.captures_iter(line).map(|groups| {
        let label = groups[2].replace("%20", " ").replace('+', " ");
        Mark {
            edge: if &groups[1] == BEGIN {
                Edge::Begin
            } else {
                Edge::End
            },
            contents: if PRIVATE_KEY.is_match(&label) {
                Contents::PrivateKey
            } else {
                Contents::SomethingPublic
            },
            range: groups.get_match().range(),
        }
    })
}

fn putty_marks_in(line: &str) -> impl Iterator<Item = (Mark, usize)> {
    LINES_OF_PUTTY.captures_iter(line).filter_map(|groups| {
        let mark = Mark {
            edge: Edge::Begin,
            contents: if &groups[1] == "Private" {
                Contents::PrivateKey
            } else {
                Contents::SomethingPublic
            },
            range: groups.get_match().range(),
        };
        Some((mark, groups[2].parse().ok()?))
    })
}

impl Block {
    fn around(line: &str, mark: &Mark, start: usize) -> Self {
        let before = line[..mark.range.start].rsplit(LINE_BREAK).next();
        let after = line[mark.range.end..].split(LINE_BREAK).next();
        Self {
            contents: mark.contents,
            start,
            letters_before: letters_of(&without_escapes(before.unwrap_or_default())),
            letters_after: letters_of(&without_escapes(after.unwrap_or_default())),
        }
    }

    fn without_marks() -> Self {
        Self {
            contents: Contents::SomethingPublic,
            start: 0,
            letters_before: String::new(),
            letters_after: String::new(),
        }
    }

    fn base64_in(&self, line: &str) -> String {
        if line.contains(LINE_BREAK) && holds_an_address(line) {
            return String::new();
        }
        line.split(LINE_BREAK)
            .filter_map(|text| {
                let text = without_escapes(text);
                let text = &text[end_of_the_letters(&text, &self.letters_before)..];
                let text = &text[..start_of_the_letters(text, &self.letters_after)];
                let longest = BASE64.find_iter(text).max_by_key(regex::Match::len)?;
                let is_alone = !text[..longest.start()].contains(char::is_alphabetic)
                    && !text[longest.end()..].contains(char::is_alphabetic);
                is_alone.then(|| longest.as_str().to_owned())
            })
            .max_by_key(String::len)
            .unwrap_or_default()
    }
}

fn lines_of_putty(lines: &[&str], index: usize) -> Vec<usize> {
    let mut body = Vec::new();
    let Some((mark, count)) = putty_marks_in(lines[index]).last() else {
        return body;
    };
    let block = Block::around(lines[index], &mark, index + 1);
    let mut lines_without_a_key = 0;
    let written =
        written_lines(lines, block.start).take_while(|(_, line)| !LINES_OF_PUTTY.is_match(line));
    for (index, line) in written {
        if body.len() == count || lines_without_a_key == MOST_LINES_WITHOUT_A_KEY {
            break;
        }
        let base64 = block.base64_in(line);
        let added = "+".repeat(base64.len() % LETTERS_PER_GROUP);
        let base64 = base64.strip_prefix(&added).unwrap_or(&base64);
        let is_the_last = body.len() + 1 == count;
        let has_the_size = base64.len() == WIDTH_OF_PUTTY
            || (is_the_last && (1..WIDTH_OF_PUTTY).contains(&base64.len()));
        let is_the_next = !body.is_empty() && lines_without_a_key == 0;
        let is_a_key = is_the_next
            || (!is_a_path_with_a_name(base64) && (!body.is_empty() || starts_a_putty_key(base64)));
        if is_a_key && has_the_size && base64.len() % LETTERS_PER_GROUP == 0 {
            body.push(index);
            lines_without_a_key = 0;
        } else {
            lines_without_a_key += 1;
        }
    }
    body
}

fn starts_a_putty_key(base64: &str) -> bool {
    base64.starts_with(START_OF_A_PUTTY_KEY)
        || (base64.len() >= SHORTEST_LINE_OF_PUTTY
            && looks_random(base64, LETTERS_PER_CHANGE_WITH_A_WORD))
}

fn lines_before_an_end(lines: &[&str], block: &Block) -> Vec<usize> {
    let written = || {
        written_lines(lines, block.start)
            .rev()
            .map(|(index, line)| (index, block.base64_in(line)))
    };
    let width = written()
        .take(MOST_LINES_WITHOUT_A_KEY + 1)
        .filter(|(_, base64)| is_a_full_line(base64))
        .map(|(_, base64)| base64.len())
        .max();
    let Some(width) = width else {
        return Vec::new();
    };
    let mut body = Vec::new();
    let mut lines_without_a_key = 0;
    for (position, (index, base64)) in written().enumerate() {
        let is_the_last_line =
            position == 0 && (1..width).contains(&base64.len()) && !is_a_path_with_a_name(&base64);
        if is_the_last_line
            || is_a_full_line(&base64)
            || has_the_width_of_a_neighbor(&base64, width)
        {
            body.push(index);
            lines_without_a_key = 0;
            continue;
        }
        lines_without_a_key += 1;
        if lines_without_a_key == MOST_LINES_WITHOUT_A_KEY {
            break;
        }
    }
    body
}

fn lines_without_marks(lines: &[&str], parts: &HashMap<usize, KeyPart>) -> Vec<usize> {
    let block = Block::without_marks();
    let base64_in = |index: usize| block.base64_in(text_after_the_file(lines[index]));
    let is_like = |index: &usize, width: usize| {
        let base64 = base64_in(*index);
        !parts.contains_key(index)
            && !is_a_path_with_a_name(&base64)
            && has_the_width_of_a_neighbor(&base64, width)
            && (looks_random(&base64, LETTERS_PER_CHANGE) || !has_a_name(&base64))
    };
    let mut body = Vec::new();
    let mut position = 0;
    while position < lines.len() {
        let index = position;
        position += 1;
        if parts.contains_key(&index) || lines[index].len() < SHORTEST_LINE_WITHOUT_MARKS {
            continue;
        }
        let base64 = base64_in(index);
        if base64.len() < SHORTEST_LINE_WITHOUT_MARKS || !is_a_full_line(&base64) {
            continue;
        }
        let width = base64.len();
        let before = (0..index).rev().take_while(|index| is_like(index, width));
        body.extend(before);
        let after = (position..lines.len()).take_while(|index| is_like(index, width));
        position += after.count();
        if position < lines.len() {
            let next = base64_in(position);
            let is_like_base64 = is_padded(&next) || looks_random(&next, LETTERS_PER_CHANGE);
            let is_the_last_line =
                is_like_base64 && !next.starts_with('/') && is_a_last_line(&next, width);
            position += usize::from(is_the_last_line);
        }
        body.extend(index..position);
    }
    body
}

fn written_lines<'a>(
    lines: &'a [&'a str],
    start: usize,
) -> impl DoubleEndedIterator<Item = (usize, &'a str)> {
    lines
        .iter()
        .copied()
        .enumerate()
        .skip(start)
        .filter(|(_, line)| !line.trim().is_empty())
}

fn lines_of_a_whole_key(lines: &[&str], block: &Block, end: usize) -> Vec<usize> {
    let body = lines_of_a_key(&lines[..end], block, usize::MAX);
    let Some(start) = body.first().copied() else {
        return body;
    };
    let written = written_lines(&lines[..end], start).count();
    if body.len() * WRITTEN_LINES_PER_KEY_LINE < written {
        return body;
    }
    (start..=end)
        .filter(|index| body.binary_search(index).is_ok() || !holds_an_address(lines[*index]))
        .collect()
}

fn lines_of_a_key(lines: &[&str], block: &Block, most_lines_without_a_key: usize) -> Vec<usize> {
    let written =
        || written_lines(lines, block.start).map(|(index, line)| (index, block.base64_in(line)));
    let first_full_line = written()
        .take(most_lines_without_a_key)
        .find(|(_, base64)| is_a_full_line(base64));
    let Some((_, first_full_line)) = first_full_line else {
        return Vec::new();
    };
    let mut body = Vec::new();
    let mut width = first_full_line.len();
    let mut lines_without_a_key = 0;
    for (index, base64) in written() {
        let is_a_neighbor = has_the_width_of_a_neighbor(&base64, width);
        if is_a_neighbor || is_a_full_line(&base64) {
            body.push(index);
            width = if is_a_neighbor { base64.len() } else { width };
            lines_without_a_key = 0;
            continue;
        }
        let is_after_the_key = lines_without_a_key == 0 && !body.is_empty();
        if is_after_the_key && is_a_last_line(&base64, width) {
            body.push(index);
        }
        lines_without_a_key += 1;
        if lines_without_a_key == most_lines_without_a_key {
            break;
        }
    }
    body
}

fn is_a_full_line(base64: &str) -> bool {
    let has_no_word = base64.len() >= SHORTEST_FULL_LINE
        && !has_a_name(base64)
        && looks_random(base64, LETTERS_PER_CHANGE);
    let starts_a_key = base64.len() >= SHORTEST_LINE_WITH_A_WORD
        && START_OF_A_KEY.is_match(base64)
        && looks_random(base64, LETTERS_PER_CHANGE_WITH_A_WORD);
    has_no_word || starts_a_key
}

fn has_the_width_of_a_neighbor(base64: &str, width: usize) -> bool {
    base64.len().abs_diff(width) <= 1
        && (looks_random(base64, LETTERS_PER_CHANGE) || !has_a_word(base64))
}

fn is_a_last_line(base64: &str, width: usize) -> bool {
    let capitals = base64.matches(char::is_uppercase).count();
    let has_no_name = !has_a_name(base64)
        && !is_a_path_of_letters(base64)
        && (base64.ends_with('=') || capitals > 1 || looks_random(base64, LETTERS_PER_CHANGE));
    base64.len() < width && (is_padded(base64) || has_no_name)
}

fn is_padded(base64: &str) -> bool {
    let first = base64.split('/').next().unwrap_or_default();
    base64.ends_with('=')
        && base64.len() % LETTERS_PER_GROUP == 0
        && !is_a_path_with_a_name(base64)
        && !WORD.is_match(first)
}

fn is_a_path_with_a_name(text: &str) -> bool {
    text.starts_with('/') && has_a_name(text)
}

fn is_a_path_of_letters(text: &str) -> bool {
    let mut bytes = text.bytes();
    text.starts_with('/') && bytes.all(|byte| byte == b'/' || byte.is_ascii_alphabetic())
}

fn looks_random(text: &str, letters_per_change: usize) -> bool {
    let changes = text
        .as_bytes()
        .windows(2)
        .filter(|pair| match (kind_of(pair[0]), kind_of(pair[1])) {
            (Some(first), Some(second)) => first != second,
            (Some(_) | None, None) | (None, Some(_)) => false,
        })
        .count();
    text.contains(char::is_uppercase)
        && text.contains(char::is_numeric)
        && changes * letters_per_change >= text.len()
}

fn has_a_word(text: &str) -> bool {
    text.split('/').any(|piece| WORD.is_match(piece))
}

fn has_a_name(text: &str) -> bool {
    let mut pieces = text.split('/');
    has_a_word(text) || pieces.any(|piece| piece.len() >= SHORTEST_NAME && NAME.is_match(piece))
}

fn kind_of(byte: u8) -> Option<CharacterKind> {
    match byte {
        b'a'..=b'z' => Some(CharacterKind::Lowercase),
        b'A'..=b'Z' => Some(CharacterKind::Uppercase),
        b'0'..=b'9' => Some(CharacterKind::Digit),
        _ => None,
    }
}

fn letters_of(text: &str) -> String {
    text.chars()
        .filter(|character| character.is_alphabetic())
        .collect()
}

fn end_of_the_letters(text: &str, letters: &str) -> usize {
    let mut found = text
        .char_indices()
        .filter(|(_, character)| character.is_alphabetic());
    letters
        .chars()
        .map(|letter| found.next().filter(|(_, character)| *character == letter))
        .try_fold(0, |_, found| {
            found.map(|(start, letter)| start + letter.len_utf8())
        })
        .unwrap_or(0)
}

fn start_of_the_letters(text: &str, letters: &str) -> usize {
    let mut found = text
        .char_indices()
        .rev()
        .filter(|(_, character)| character.is_alphabetic());
    letters
        .chars()
        .rev()
        .map(|letter| found.next().filter(|(_, character)| *character == letter))
        .try_fold(text.len(), |_, found| found.map(|(start, _)| start))
        .unwrap_or(text.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    const FULL_LINE: &str = "Abc/D3f+Gh1i0Jk1Abc/D3f+Gh1i0Jk1";

    fn text_of(kind: &str, lines: &[&str]) -> String {
        lines
            .join("\n")
            .replace("END", &format!("-----END {kind}-----"))
            .replace("BEGIN", &format!("-----BEGIN {kind}-----"))
            .replace("FULL", FULL_LINE)
    }

    fn body_of(kind: &str, lines: &[&str]) -> Vec<usize> {
        let mut found = Vec::from_iter(lines_of_keys(&text_of(kind, lines)).into_keys());
        found.sort_unstable();
        found
    }

    #[test]
    fn everything_inside_a_whole_private_key_is_the_body() {
        for (lines, expected) in [
            (
                vec!["https://l.br/a;BEGIN", "https://l.br/a;FULL", "END"],
                vec![1, 2],
            ),
            (
                vec!["BEGIN", "FULL", r"https:\/\/l.br\/a", "END"],
                vec![1, 3],
            ),
            (
                vec!["/a", "BEGIN", "FULL", "/cd", "", "e", "END", "/f"],
                vec![2, 3, 4, 5, 6],
            ),
            (
                vec!["BEGIN", "A: b", "", "FULL", "/b", "=c", "END"],
                vec![3, 4, 5, 6],
            ),
            (
                vec!["a:1:BEGIN", "a-2-FULL", "a-3-/b", "a:4:END", "a:5:/c"],
                vec![1, 2, 3],
            ),
            (
                vec!["10:15 BEGIN", "10:15 FULL", "10:16 END", "/c"],
                vec![1, 2],
            ),
            (
                vec!["BEGIN", "FULL", "[...]", "/d=END", "/e"],
                vec![1, 2, 3],
            ),
            (vec!["BEGIN", "FULL$", "/b$", "END$", "/c"], vec![1, 2, 3]),
            (
                vec!["BEGIN", "FULL", "ENDBEGIN", "FULL", "END", "/d"],
                vec![1, 2, 3, 4],
            ),
            (vec!["BEGIN", "FULL", "https://l.br/a", "END"], vec![1, 3]),
            (vec!["BEGIN/bEND", "FULL", "END"], vec![1, 2]),
            (vec!["FULL", "END", "FULL"], vec![0, 1]),
        ] {
            assert_eq!(body_of("RSA PRIVATE KEY", &lines), expected, "{lines:?}");
        }
    }

    #[test]
    fn what_is_between_two_marks_without_a_key_is_read() {
        for (lines, expected) in [
            (vec!["BEGIN", "/clientes/listar", "/Pedidos", "END"], vec![]),
            (
                vec!["BEGIN", "/a", "FULL", "/b", "/c", "/d", "END"],
                vec![2],
            ),
            (
                vec!["BEGIN", "/a", "FULL", "/b", "/c", "END"],
                vec![2, 3, 4, 5],
            ),
        ] {
            assert_eq!(body_of("PRIVATE KEY", &lines), expected, "{lines:?}");
        }
    }

    #[test]
    fn without_the_end_only_the_lines_of_a_key_are_the_body() {
        for (lines, expected) in [
            (vec!["BEGIN", "FULL", "/ListarPedidos/ObterFatura"], vec![1]),
            (vec!["BEGIN", "FULL", "/CLIENTES/CADASTRO"], vec![1]),
            (vec!["BEGIN", "/aB3dE", "FULL"], vec![2]),
            (
                vec!["BEGIN", "FULL", "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA="],
                vec![1],
            ),
            (vec!["BEGIN", "FULL", "kwIDAQAB"], vec![1, 2]),
            (vec!["BEGIN", "FULL", "/Ab/cd/ef/gh"], vec![1]),
            (
                vec![
                    "BEGIN",
                    "FULL",
                    "aB3dE6gH9jK2mN5pQ8sT1vW4",
                    "/clientes/listar/pedidos",
                ],
                vec![1, 2],
            ),
            (
                vec!["BEGIN", "FULL", "/clientes/listar/pedidos/abertos"],
                vec![1],
            ),
            (
                vec!["BEGIN", "/word/Gh1i0Jk1Abc/D3f+Gh1i0Jk1x9", "FULL"],
                vec![1, 2],
            ),
            (vec!["BEGIN", "FULL", "FULL", "/bC1", "/dE2"], vec![1, 2, 3]),
            (vec!["BEGIN", "FULL", "", "FULL", "/bc", "/dE2"], vec![1, 3]),
            (vec!["BEGIN", "FULL", "ab=", "/dE2"], vec![1, 2]),
            (vec!["BEGIN", "FULL", "/Clientes/Listar"], vec![1]),
            (vec!["/a/b:BEGIN", "/a/b-FULL", "/a/b-c1="], vec![1, 2]),
            (vec!["BEGIN", "A: b", "", "FULL", "11144477735"], vec![3]),
            (
                vec!["a:BEGIN", "a-FULL", "a-FULL", "--", "/dE2"],
                vec![1, 2],
            ),
            (
                vec!["BEGIN", "FULL", "[...]", "FULL", "", "/bC1", "/dE2"],
                vec![1, 3, 5],
            ),
            (
                vec!["9 BEGIN", "10 FULL", "11 FULLa1", "12 /bC1"],
                vec![1, 2, 3],
            ),
            (vec!["'BEGIN\\n' +", "'FULL\\n' +", "'/bC1' +"], vec![1, 2]),
            (vec!["BEGIN", "FULL", "https://l.br/FULL"], vec![1]),
            (
                vec!["BEGIN", "FULL", "BEGIN", "FULL", "/b", "END"],
                vec![1, 3, 4, 5],
            ),
        ] {
            assert_eq!(body_of("RSA PRIVATE KEY", &lines), expected, "{lines:?}");
        }
    }

    #[test]
    fn a_public_block_only_loses_the_lines_of_a_key() {
        for (lines, expected) in [
            (
                vec!["BEGIN", "FULL", "FULL", "bC==", "END", "/a"],
                vec![1, 2, 3],
            ),
            (vec!["BEGIN", "FULL", "/a", "/B", "END"], vec![1]),
        ] {
            assert_eq!(body_of("CERTIFICATE", &lines), expected, "{lines:?}");
        }
    }

    #[test]
    fn a_key_in_one_line_can_have_a_word_inside() {
        for line in [
            "++MC4CAQAwBQYDK2VwBCIEIN11xYEkMSSed97GeKjQewqTjpCrPYGF1x/PhsjVvdup",
            "+MC4CAQAwBQYDK2VwBCIEIG/qgn/9NapR9gzti+SDIVVvVVJwm6z9G/8hbhjnoo2h",
            "b3BlbnNzaC1rZXktdjEAAAAABG5vbmUAAAAEbm9uZQ/abc/aB3dE6gH9jK2mN5pQ8sT1",
            "MC4CAQAwBQYDK2VwBCIEIG/qgn/9NapR9gzti+SDIVVvVVJwm6z9G/8hbhjnoo2h",
            "MC4CAQAwBQYDK2VwBCIEIPPFF7BAW+/jzurRNZJ/HAW2OP8hcua+GPEAP2CLbA/9",
        ] {
            assert_eq!(body_of("PRIVATE KEY", &["BEGIN", line, "END"]), [1, 2]);
            assert_eq!(body_of("PRIVATE KEY", &["BEGIN", line]), [1]);
            let path = format!("/{line}");
            assert_eq!(
                body_of("PRIVATE KEY", &["BEGIN", &path]),
                Vec::<usize>::new()
            );
        }
    }

    #[test]
    fn a_line_without_marks_is_found_once() {
        let line = "aB3/dE6gH9jK2mN5pQ8sT1vW4aB3/dE6gH9jK2mN5pQ8sT1vW4aB3dE6gH9jK2mN";
        let first_line = "MIIEvgIBADANBgkqhkiG9w0BAQEFAASCBKgwggSkAgEAAoIBAQFXgD0/WliV/tfg";
        let route = "ModuloVendas/PedidoDeCompra/V2/ObterItensDoPedido/editar/Anexos";
        let with_a_slash = format!("/{line}");
        let with_a_word_first = format!("/doc/{}", &line[4..]);
        let with_a_name_first = format!("/GetPedidos/{}", &line[11..]);
        let with_an_acronym = format!("/ConsultarCPF/{}", "aB3dE6gH9jK2mN5pQ8sT1vW4".repeat(2));
        let with_an_id = format!("/ListarPedidos/{}", "aB3dE6gH9jK2mN5pQ8sT1vW4".repeat(2));
        for (lines, expected) in [
            (
                vec![
                    line,
                    "BuscarItem/ObterFatura/ImprimirBoletoDeFaturaComBoletoParaVenda",
                ],
                vec![0],
            ),
            (vec![line, "/V1/X2Y"], vec![0]),
            (vec![&with_a_slash, &with_a_name_first], vec![0]),
            (vec![line, "CNPJ"], vec![0]),
            (vec![line, "CNPJ="], vec![0]),
            (vec![line, "LOJA/cd="], vec![0, 1]),
            (vec![line, "aB3dE6gH9"], vec![0, 1]),
            (vec![&with_a_slash, "/REST/V1/BOLETOS"], vec![0]),
            (vec![&with_a_slash, &with_a_word_first], vec![0]),
            (vec![&with_an_acronym], vec![]),
            (
                vec![r"\/aB3\/dE6gH9jK2mN5pQ8sT1vW4aB3\/dE6gH9jK2mN5pQ8sT1vW4aB3dE6gH9jK2m"],
                vec![0],
            ),
            (vec![line, "/a", first_line, "/b"], vec![0, 2]),
            (vec![first_line], vec![0]),
            (vec![line, "/a", "/b", route, "/c"], vec![0]),
            (vec![&with_an_id, &with_an_id], vec![]),
            (
                vec!["/Api/V2/PedidoDeVenda/ObterItensDoPedidoPorIdDoCliente/EnviarNoERP"],
                vec![],
            ),
            (
                vec!["backup/a.txt:7:/a", &format!("backup/a.txt:8:{line}")],
                vec![1],
            ),
        ] {
            assert_eq!(body_of("CERTIFICATE", &lines), expected, "{lines:?}");
        }
    }

    #[test]
    fn a_word_is_accepted_only_in_a_long_line_that_looks_random() {
        let with_a_word = "MC4/abc/".to_owned() + &"aB3".repeat(20);
        let route = "MinhaConta/Relatorios/Financeiro/Exportacao/Vendas/Mensais/V2/Detalhes";
        for (line, expected) in [
            (&with_a_word[..60], vec![1]),
            (&with_a_word[..59], vec![]),
            (&with_a_word[1..], vec![]),
            (route, vec![]),
        ] {
            assert_eq!(body_of("PRIVATE KEY", &["BEGIN", line]), expected, "{line}");
        }
    }

    #[test]
    fn a_cut_key_is_not_searched_after_ten_lines_of_something_else() {
        for (others, expected) in [(9, vec![1, 11]), (10, vec![1])] {
            let log = vec!["GET /a 200"; others];
            for next in [vec![], vec!["BEGIN"]] {
                let lines = [vec!["BEGIN", "FULL"], log.clone(), vec!["FULL"], next].concat();
                assert_eq!(body_of("PRIVATE KEY", &lines), expected, "{others}");
            }
        }
    }

    #[test]
    fn a_putty_key_is_not_searched_after_ten_lines_of_something_else() {
        let full = format!("INFO {}", "aB3/".repeat(16));
        for (others, expected) in [(9, vec![1, 11, 21]), (10, vec![1])] {
            let log = vec!["GET /a 200"; others];
            let lines = [
                vec!["INFO Private-Lines: 14", &full],
                log.clone(),
                vec![&full],
                log,
                vec![&full],
            ]
            .concat();
            assert_eq!(body_of("PRIVATE KEY", &lines), expected, "{others}");
        }
    }

    #[test]
    fn the_end_is_searched_in_the_ten_lines_before_it() {
        for (others, last, expected) in [
            (9, vec![], vec![0]),
            (10, vec![], vec![]),
            (9, vec!["/bC1"], vec![0, 10]),
            (10, vec!["/bC1"], vec![]),
        ] {
            let lines = [vec!["FULL"], vec!["GET /a 200"; others], last, vec!["END"]].concat();
            let found = body_of("CERTIFICATE", &lines);
            assert_eq!(found, expected, "{others}");
        }
    }

    #[test]
    fn a_line_with_the_width_of_the_key_can_have_a_name_inside() {
        let with_a_name = "NhAAAAAwEAAQAAAYEA/WTAvptvxcQIDA";
        for lines in [
            ["BEGIN", "FULL", with_a_name],
            ["BEGIN", with_a_name, "FULL"],
        ] {
            assert_eq!(body_of("PRIVATE KEY", &lines), [1, 2], "{lines:?}");
        }
    }

    #[test]
    fn a_last_line_has_no_name_or_is_padded() {
        for (last, expected) in [
            ("/v1/GetPedidos", vec![1]),
            ("/v1/GetNota", vec![1, 2]),
            ("aB3dE6gH/word/9jK2mN5pQ=", vec![1, 2]),
            ("aB3dE6gH/word/9jK2mN5p=", vec![1]),
            ("/boleto/MTIzNDU2Nzg5MDE=", vec![1]),
            ("pedidos/MTIzNDU2Nzg5MDE=", vec![1]),
            ("clientes/aB3d", vec![1]),
        ] {
            let lines = ["BEGIN", "FULL", last];
            assert_eq!(body_of("PRIVATE KEY", &lines), expected, "{last}");
        }
    }

    #[test]
    fn a_whole_key_is_searched_until_its_end() {
        let log = vec!["GET /a 200"; 30];
        let lines = [
            vec!["BEGIN", "FULL"],
            log.clone(),
            vec!["FULL", "/bC1", "END"],
        ]
        .concat();
        assert_eq!(body_of("PRIVATE KEY", &lines), [1, 32, 33]);
        let lines = [vec!["BEGIN"], log, vec!["FULL", "END"]].concat();
        assert_eq!(body_of("PRIVATE KEY", &lines), [31, 32]);
    }

    #[test]
    fn a_line_of_a_key_is_searched_in_the_next_ten_lines() {
        for (headers, expected) in [(9, vec![10]), (10, vec![])] {
            let lines = [vec!["BEGIN"], vec!["A: b"; headers], vec!["FULL"]].concat();
            assert_eq!(body_of("PRIVATE KEY", &lines), expected, "{headers}");
        }
    }

    #[test]
    fn a_line_of_a_key_has_the_letters_of_the_mark_around_it() {
        for (lines, expected) in [
            (vec!["BEGIN a&amp;b", "FULL a&amp;b"], vec![1]),
            (vec![r"C:\temp\a BEGIN", r"C:\temp\a FULL"], vec![1]),
            (vec!["a&amp;b BEGIN", "a&amp;b FULL"], vec![1]),
            (vec!["BEGIN", "https://l.br/a\\nFULL\\n"], vec![]),
            (vec!["k\\nx:BEGIN;y\\nz", "x:FULL;y"], vec![1]),
            (
                vec!["BEGIN", r"Abc\/D3f+Gh1i0Jk1Abc\/D3f+Gh1i0Jk1"],
                vec![1],
            ),
            (
                vec!["a/b_c:BEGIN", "a/b_c-FULL", "a/b_c-bC1", "d-FULL"],
                vec![1, 2],
            ),
            (vec!["a.txt:9:BEGIN", "a.txt-10-FULL"], vec![1]),
            (
                vec!["10:15 é BEGIN", "10:16 é FULL", "10:16 GET FULL"],
                vec![1],
            ),
            (vec!["l.push('BEGIN')", "l.push('FULL')"], vec![1]),
            (vec!["<p>BEGIN</p>", "<p>FULL</p>", "<b>FULL</b>"], vec![1]),
            (vec!["A=\"BEGIN", "FULL", "FULL\""], vec![1, 2]),
            (vec!["https://l.br/a;BEGIN", "https://l.br/a;FULL"], vec![1]),
            (vec!["x BEGIN\\nFULL\\nab", "cd\\nFULL\\nef"], vec![1]),
        ] {
            assert_eq!(body_of("CERTIFICATE", &lines), expected, "{lines:?}");
        }
    }

    #[test]
    fn a_word_inside_a_key_is_accepted_only_at_the_width_of_the_line_above() {
        let with_a_word = |width: usize| format!("/word/{}", "aB3".repeat(10))[..width].to_owned();
        let full = "aB3".repeat(10) + "aB";
        let shorter = "aB3".repeat(8);
        for (widths, expected) in [
            (vec![with_a_word(31), with_a_word(30)], vec![1, 2, 3]),
            (vec![with_a_word(28)], vec![1]),
            (vec![shorter, with_a_word(32)], vec![1, 2, 3]),
        ] {
            let lines = [vec!["BEGIN".to_owned(), full.clone()], widths].concat();
            let lines: Vec<&str> = lines.iter().map(String::as_str).collect();
            assert_eq!(body_of("CERTIFICATE", &lines), expected, "{lines:?}");
        }
    }

    #[test]
    fn a_path_or_a_token_is_not_a_line_of_a_key() {
        let code = "aB3dE6gH9jK2mN5pQ8sT1vW4";
        for (line, expected) in [
            (format!("/GetConta/{code}"), true),
            (format!("/ContaPJ/{code}"), true),
            (format!("/GetPedidos/{code}"), false),
            (format!("/PixCobranca/{code}"), false),
            (format!("/idCliente/{code}"), false),
            (format!("/EmitirNFe/{code}"), false),
            (format!("/PedidosV2/{code}"), false),
            (format!("/ObterPedidoEItem/{code}"), false),
            (format!("/ListarPedidos/{code}"), false),
            (format!("/meusPedidos/{code}"), false),
            ("/ObterDadosDoPedidoPorId".to_owned(), false),
            ("/BuscarClientePorCpfOuCnpj".to_owned(), false),
            (format!("usuarios/{code}{code}/pedidos/{code}"), false),
            (format!("8080/clientes/{code}{code}/editar"), false),
            (format!("/api/{code}"), false),
            (format!("{code} HTTP"), false),
            (code.to_owned(), true),
            (code[1..].to_owned(), false),
            (format!("/{code}"), true),
            (format!("/{code}/Editar"), false),
            (format!("/abrir/{code}"), false),
            (format!("GET /{code}"), false),
            (format!("/a?b={code}"), false),
            (format!("{code}.{code}"), false),
            (
                "/AdminPortal/ContasReceber/RelatorioMensal".to_owned(),
                false,
            ),
            ("/ObterListaPedidosCliente".to_owned(), false),
            ("a1b2c3d4".repeat(8), false),
        ] {
            let found = body_of("CERTIFICATE", &["BEGIN", &line]);
            assert_eq!(!found.is_empty(), expected, "{line}");
        }
    }

    #[test]
    fn a_putty_key_has_the_lines_that_it_counts() {
        let full = "aB3/".repeat(16);
        let shorter = "aB3/".repeat(12);
        let with_a_plus = format!("+{full}");
        let a_route = format!("/ListarClientes/{}", &full[..48]);
        let in_a_merge = format!("++{full}");
        let starts_with_a_plus = format!("+{}", &full[1..]);
        for (lines, expected) in [
            (
                vec![
                    "Private-Lines: 1",
                    "/boletos/aB3dE6gH9jK2mN5pQ8sT1vW4aB3dE6g",
                ],
                vec![],
            ),
            (vec!["Private-Lines: 14", &a_route], vec![]),
            (
                vec!["Private-Lines: 2", &full, "GET /a 200", "/pedidos/lista96"],
                vec![1],
            ),
            (
                vec!["Private-Lines: 2", &full, "GET /a 200", "/bC="],
                vec![1, 3],
            ),
            (
                vec![
                    "Private-Lines: 1",
                    "GET /a 200",
                    "AAAAFPeqdAp/6xdKSYvEiyCGtkcRMGba",
                ],
                vec![2],
            ),
            (
                vec!["Private-Lines: 3", &full, "GET /a 200", &full, "/bC="],
                vec![1, 3, 4],
            ),
            (
                vec!["++Private-Lines: 2", &in_a_merge, "++/bC=", "++/abc"],
                vec![1, 2],
            ),
            (vec!["Private-Lines: 1", "/aB3dE6g"], vec![]),
            (vec!["Private-Lines: 1", &full[..42]], vec![]),
            (vec!["Private-Lines: 14", &full, "/pedidos"], vec![1]),
            (
                vec!["Private-Lines: 1", "AAAAFPeqdAp/6xdKSYvEiyCGtkcRMGba"],
                vec![1],
            ),
            (
                vec![
                    "Private-Lines: 1",
                    "/clientes/cadastro/pedidos/emitidos/hoje",
                ],
                vec![],
            ),
            (
                vec!["Public-Lines: 2", &starts_with_a_plus, "/bC="],
                vec![1, 2],
            ),
            (vec!["Public-Lines: 2", &full, "/bC=", "/abc"], vec![1, 2]),
            (vec!["Private-Lines: 1", &shorter, "/abc"], vec![1]),
            (
                vec!["Private-Lines: 2", &full, "", "/bcd/efg", "/abc"],
                vec![1, 3],
            ),
            (
                vec!["a:9:Private-Lines: 2", "a-10-/bC=", "b-11-/bC="],
                vec![],
            ),
            (
                vec!["+Private-Lines: 2", &with_a_plus, "+/bC=", "+/abc"],
                vec![1, 2],
            ),
            (vec!["Private-Lines: 9", &full], vec![1]),
            (
                vec!["Private-Lines: 14", "/clientes", "/pedidos", "/a/b"],
                vec![],
            ),
            (
                vec!["Private-Lines: 14", &full, "https://l.br/a", "/a/b"],
                vec![1],
            ),
        ] {
            assert_eq!(body_of("PRIVATE KEY", &lines), expected, "{lines:?}");
        }
    }

    #[test]
    fn a_putty_key_is_found_by_the_width_of_its_lines() {
        let full = "aB3/".repeat(16);
        let starts_with_a_plus = format!("+{}", &full[1..]);
        for (width, plus, expected) in [
            (64, "", vec![1, 2]),
            (64, "+", vec![1, 2]),
            (63, "", vec![]),
            (42, "", vec![]),
            (40, "", vec![]),
        ] {
            for line in [&full[..width], &starts_with_a_plus[..width]] {
                let lines =
                    ["Private-Lines: 2", line, "/bC="].map(|line| format!("a:{plus}{line}"));
                let lines: Vec<&str> = lines.iter().map(String::as_str).collect();
                assert_eq!(body_of("PRIVATE KEY", &lines), expected, "{lines:?}");
            }
        }
    }

    #[test]
    fn without_the_start_the_key_is_searched_from_the_end() {
        for (lines, expected) in [
            (vec!["FULL", "/clientes/novo", "END"], vec![0]),
            (vec!["FULL", "GET /b", "FULL", "/bC1", "END"], vec![0, 2, 3]),
            (
                vec![
                    "/word/Gh1i0Jk1Abc/D3f+Gh1i0Jk1x9",
                    "FULL",
                    "aB3dE6gH9jK2mN5pQ8sT1vW4",
                    "END",
                ],
                vec![0, 1, 2],
            ),
            (vec!["FULL", "FULL", "abcd", "END"], vec![0, 1, 2]),
            (vec!["https://l.br/a", "GET /b HTTP/1.1", "END"], vec![]),
            (vec!["https://l.br/a", "/bC1=", "END"], vec![]),
            (vec!["FULL", "https://l.br/a", "END"], vec![0]),
            (
                vec!["FULL", "/word/Gh1i0Jk1Abc/D3f+Gh1i0Jk1x9", "/bC1=", "END"],
                vec![0, 1, 2],
            ),
            (
                vec!["/a", "FULL", "FULL", "", "/bC1", "END", "/c"],
                vec![1, 2, 4],
            ),
            (vec!["/bC1", "FULL", "END"], vec![1]),
            (
                vec!["/word/Gh1i0Jk1Abc/D3f+Gh1i0Jk1x9", "FULL", "END"],
                vec![0, 1],
            ),
            (vec!["FULL", "/bC1", "/dE2", "END"], vec![0, 2]),
        ] {
            for kind in ["PRIVATE KEY", "CERTIFICATE"] {
                let found = lines_of_keys(&text_of(kind, &lines));
                let mut inside: Vec<usize> = found
                    .into_iter()
                    .filter_map(|(index, part)| (part == KeyPart::Inside).then_some(index))
                    .collect();
                inside.sort_unstable();
                assert_eq!(inside, expected, "{kind} {lines:?}");
            }
        }
    }

    #[test]
    fn only_a_private_key_is_found_in_a_line() {
        for (line, expected) in [
            ("BEGIN\\n/b\\nEND\\n", vec!["\\n/b\\n"]),
            ("a BEGIN", vec![""]),
            ("BEGIN /b https://l.br/a", vec![" /b "]),
            ("BEGIN/bEND BEGIN/cEND", vec!["/b", "/c"]),
            ("BEGIN/b BEGIN/c", vec!["/b ", "/c"]),
            ("/a END", vec![]),
        ] {
            let line = text_of("PRIVATE KEY", &[line]);
            let found: Vec<&str> = private_keys_in(&line)
                .into_iter()
                .map(|range| &line[range])
                .collect();
            assert_eq!(found, expected, "{line}");
        }
        for (label, expected) in [
            (" CERTIFICATE", 0),
            (" RSA PUBLIC KEY", 0),
            (" OPENSSH PRIVATE KEY", 1),
            (" PGP PRIVATE KEY BLOCK", 1),
            (" SSH2 ENCRYPTED PRIVATE KEY ", 1),
            ("%20PRIVATE%20KEY", 1),
            ("+RSA+PRIVATE+KEY", 1),
            (" OpenVPN tls-crypt-v2 client key", 1),
        ] {
            for line in [
                format!("/a?b=-----BEGIN{label}-----%0AMC4"),
                format!("---- BEGIN{label}----"),
            ] {
                assert_eq!(private_keys_in(&line).len(), expected, "{line}");
            }
        }
    }
}
