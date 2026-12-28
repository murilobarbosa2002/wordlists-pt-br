use std::collections::HashSet;
use std::ops::Range;
use std::sync::LazyLock;

use regex::Regex;

use crate::target::urls::{holds_an_address, without_escapes};
use crate::url_terms::URL_START;

const BEGIN: &str = "BEGIN";
const EDGE: &str = "-{4,5} ?(BEGIN|END)(?: |\\+|%20)";
const LINE_BREAK: &str = "\\n";
const STARTS_OF_A_KEY: [&str; 2] = ["M", "b3BlbnNzaC1rZXk"];
const MOST_LINES_WITHOUT_A_KEY: usize = 10;
const SHORTEST_FULL_LINE: usize = 24;
const SHORTEST_LINE_WITH_A_WORD: usize = 60;
const SHORTEST_WORD: usize = 3;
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
static END_OF_A_KEY: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(&format!("{EDGE}|(?i:{URL_START})")).unwrap());
static BASE64: LazyLock<Regex> = LazyLock::new(|| Regex::new("[A-Za-z0-9+/]+={0,2}").unwrap());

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

pub fn body_lines(text: &str) -> HashSet<usize> {
    let lines: Vec<&str> = text.lines().collect();
    let mut body = HashSet::new();
    let mut open: Option<Block> = None;
    for (index, line) in lines.iter().enumerate() {
        let marks: Vec<Mark> = marks_in(line).collect();
        let (Some(first), Some(last)) = (marks.first(), marks.last()) else {
            continue;
        };
        if let Some(block) = open {
            body.extend(match (block.contents, first.edge) {
                (Contents::PrivateKey, Edge::End) => lines_of_a_whole_key(&lines, &block, index),
                (Contents::PrivateKey, Edge::Begin)
                | (Contents::SomethingPublic, Edge::Begin | Edge::End) => {
                    lines_of_a_key(&lines[..index], &block, MOST_LINES_WITHOUT_A_KEY)
                }
            });
        }
        open = match last.edge {
            Edge::Begin => Some(Block::after(line, last, index + 1)),
            Edge::End => None,
        };
    }
    if let Some(block) = open {
        body.extend(lines_of_a_key(&lines, &block, MOST_LINES_WITHOUT_A_KEY));
    }
    body
}

pub fn private_keys_in(text: &str) -> Vec<Range<usize>> {
    marks_in(text)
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

impl Block {
    fn after(line: &str, mark: &Mark, start: usize) -> Self {
        let before = line[..mark.range.start].rsplit(LINE_BREAK).next();
        let after = line[mark.range.end..].split(LINE_BREAK).next();
        Self {
            contents: mark.contents,
            start,
            letters_before: letters_of(&without_escapes(before.unwrap_or_default())),
            letters_after: letters_of(&without_escapes(after.unwrap_or_default())),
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

fn lines_of_a_whole_key(lines: &[&str], block: &Block, end: usize) -> Vec<usize> {
    let body = lines_of_a_key(&lines[..end], block, usize::MAX);
    let Some(start) = body.first().copied() else {
        return body;
    };
    let written = lines[start..end]
        .iter()
        .filter(|line| !line.trim().is_empty())
        .count();
    if body.len() * WRITTEN_LINES_PER_KEY_LINE < written {
        return body;
    }
    (start..=end)
        .filter(|index| body.binary_search(index).is_ok() || !holds_an_address(lines[*index]))
        .collect()
}

fn lines_of_a_key(lines: &[&str], block: &Block, most_lines_without_a_key: usize) -> Vec<usize> {
    let written = || {
        let lines = lines.iter().enumerate().skip(block.start);
        lines
            .filter(|(_, line)| !line.trim().is_empty())
            .map(|(index, line)| (index, block.base64_in(line)))
    };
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
        && !has_a_word(base64)
        && looks_random(base64, LETTERS_PER_CHANGE);
    let start = base64.trim_start_matches('+');
    let starts_a_key = base64.len() >= SHORTEST_LINE_WITH_A_WORD
        && STARTS_OF_A_KEY.iter().any(|key| start.starts_with(key))
        && looks_random(base64, LETTERS_PER_CHANGE_WITH_A_WORD);
    has_no_word || starts_a_key
}

fn has_the_width_of_a_neighbor(base64: &str, width: usize) -> bool {
    base64.len().abs_diff(width) <= 1
        && (looks_random(base64, LETTERS_PER_CHANGE) || !has_a_word(base64))
}

fn is_a_last_line(base64: &str, width: usize) -> bool {
    let capitals = base64.matches(char::is_uppercase).count();
    base64.len() < width
        && !has_a_word(base64)
        && !is_a_path_of_letters(base64)
        && (base64.ends_with('=') || capitals > 1 || looks_random(base64, LETTERS_PER_CHANGE))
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
    text.split('/').any(|piece| {
        let letters = piece.strip_prefix(char::is_uppercase).unwrap_or(piece);
        letters.len() >= SHORTEST_WORD && letters.bytes().all(|byte| byte.is_ascii_lowercase())
    })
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
        let mut found = Vec::from_iter(body_lines(&text_of(kind, lines)));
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
            (vec!["BEGIN/bEND", "FULL", "END"], vec![]),
            (vec!["FULL", "END", "FULL"], vec![]),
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
