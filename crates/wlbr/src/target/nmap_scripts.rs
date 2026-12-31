use std::borrow::Cow;
use std::sync::LazyLock;

use regex::{Captures, Regex};

use crate::target::credentials::starts_with_a_domain;
use crate::target::grep::{is_a_file, text_after_the_file, text_of_a_line_around};
use crate::target::text_in_lines::TextInLines;
use crate::text_decoding::decode_utf8_or_latin1;
use crate::url_terms::has_scheme;

const NAME_OF_THE_RULES: &str = "| http-robots.txt: ";
const START_OF_A_LINE: &str = "| ";
const START_OF_THE_LAST_LINE: &str = "|_";
const NO_BREAK_SPACE: char = '\u{a0}';
const START_OF_A_PATTERN: [char; 3] = ['/', '*', '?'];

static HEADER_OF_THE_RULES: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^\| http-robots\.txt: ([0-9]+) disallowed entr(?:y|ies)(?: \(([0-9]+) shown\))?")
        .unwrap()
});
static OUTPUT_IN_XML: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"<script id="([^"\n]+)" output="([^"\n]*)""#).unwrap());
static LINE_OF_A_SCRIPT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^\s*(?:\||</?(?:elem|hostscript|ports?|script|table)\b)").unwrap()
});
static ESCAPED_LETTERS: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?:\\x[89A-F][0-9A-F])+").unwrap());
static ENTITIES: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"&(?:amp|apos|gt|lt|quot);|(?:&#(?:x[0-9A-Fa-f]{1,6}|[0-9]{1,7});)+").unwrap()
});

pub fn with_the_scripts_of_nmap_in_lines(text: &str) -> TextInLines<'_> {
    let has_a_script = OUTPUT_IN_XML.is_match(text)
        || text.contains(NAME_OF_THE_RULES)
        || ESCAPED_LETTERS.is_match(text);
    if !has_a_script {
        return TextInLines::unchanged(text);
    }
    let lines: Vec<(usize, Cow<'_, str>)> = (1..)
        .zip(text.lines())
        .flat_map(|(number, line)| {
            let lines = with_the_outputs_in_lines(line).into_iter();
            lines.map(move |line| (number, with_the_letters(line)))
        })
        .collect();
    let mut text = String::with_capacity(text.len());
    let mut numbers = Vec::new();
    let mut lines_of_rules = 0;
    for (index, (number, line)) in lines.iter().enumerate() {
        let mut add = |line: &str| {
            text.push_str(line);
            text.push('\n');
            numbers.push(*number);
        };
        if lines_of_rules > 0 {
            lines_of_rules -= 1;
            add(START_OF_A_LINE);
            for address in rules_in(line).filter_map(address_of_a_rule) {
                add(&format!("{START_OF_A_LINE}{address}"));
            }
            continue;
        }
        if let Some(rules) = rules_after_the_header(line) {
            lines_of_rules = lines_with_the_rules(&lines[index + 1..], rules).unwrap_or_default();
        }
        add(line);
    }
    TextInLines::changed(text, numbers)
}

fn with_the_outputs_in_lines(line: &str) -> Vec<Cow<'_, str>> {
    let without_the_outputs = OUTPUT_IN_XML.replace_all(line, "<script id=\"$1\"");
    let mut lines = vec![without_the_outputs];
    for script in OUTPUT_IN_XML.captures_iter(line) {
        let (_, [name, output]) = script.extract();
        lines.extend(
            lines_of_a_script(name, &without_entities(output))
                .into_iter()
                .map(Cow::Owned),
        );
    }
    lines
}

fn lines_of_a_script(name: &str, output: &str) -> Vec<String> {
    let output = format!("{name}: {output}");
    let mut lines: Vec<String> = output
        .lines()
        .map(|line| format!("{START_OF_A_LINE}{line}"))
        .collect();
    if let Some(last) = lines.last_mut() {
        last.replace_range(..START_OF_A_LINE.len(), START_OF_THE_LAST_LINE);
    }
    lines
}

fn with_the_letters(line: Cow<'_, str>) -> Cow<'_, str> {
    if !LINE_OF_A_SCRIPT.is_match(text_in_the_file(&line)) || !ESCAPED_LETTERS.is_match(&line) {
        return line;
    }
    let letters = |escaped: &Captures| {
        let bytes = escaped[0]
            .split("\\x")
            .filter_map(|byte| u8::from_str_radix(byte, 16).ok());
        decode_utf8_or_latin1(&Vec::from_iter(bytes))
    };
    Cow::Owned(ESCAPED_LETTERS.replace_all(&line, letters).into_owned())
}

fn without_entities(output: &str) -> Cow<'_, str> {
    ENTITIES.replace_all(output, |entity: &Captures| match &entity[0] {
        "&amp;" => "&".to_owned(),
        "&apos;" => "'".to_owned(),
        "&gt;" => ">".to_owned(),
        "&lt;" => "<".to_owned(),
        "&quot;" => "\"".to_owned(),
        numbers => text_of_the_numbers(numbers),
    })
}

fn text_of_the_numbers(entities: &str) -> String {
    let numbers = entities
        .split(';')
        .filter_map(|entity| entity.strip_prefix("&#"))
        .filter_map(|number| match number.strip_prefix('x') {
            Some(hexadecimal) => u32::from_str_radix(hexadecimal, 16).ok(),
            None => number.parse().ok(),
        });
    let numbers: Vec<u32> = numbers.collect();
    let bytes: Option<Vec<u8>> = numbers
        .iter()
        .map(|number| u8::try_from(*number).ok())
        .collect();
    bytes
        .and_then(|bytes| String::from_utf8(bytes).ok())
        .unwrap_or_else(|| numbers.into_iter().filter_map(char::from_u32).collect())
}

fn rules_after_the_header(line: &str) -> Option<usize> {
    let numbers = HEADER_OF_THE_RULES.captures(text_in_the_file(line))?;
    let shown = numbers.get(2).or_else(|| numbers.get(1))?;
    shown.as_str().parse().ok()
}

fn lines_with_the_rules(lines: &[(usize, Cow<'_, str>)], rules: usize) -> Option<usize> {
    let mut left = rules;
    let mut has_a_path = false;
    for (index, (_, line)) in lines.iter().enumerate() {
        if may_be_of_another_script(line) {
            return None;
        }
        left = left.checked_sub(rules_in(line).count())?;
        has_a_path |= rules_in(line).any(|rule| rule.contains(START_OF_A_PATTERN));
        if text_in_the_file(line).starts_with(START_OF_THE_LAST_LINE) {
            return (left == 0 && has_a_path).then_some(index + 1);
        }
    }
    None
}

fn may_be_of_another_script(line: &str) -> bool {
    let Some(text) = text_of_a_script(line) else {
        return true;
    };
    text.starts_with(|letter: char| letter.is_ascii_whitespace())
        || rules_in(line).any(|rule| {
            rule.contains(':') && !rule.starts_with(START_OF_A_PATTERN) && !has_scheme(rule)
        })
}

fn rules_in(line: &str) -> impl Iterator<Item = &str> {
    text_of_a_script(line)
        .unwrap_or_default()
        .split_ascii_whitespace()
}

fn text_of_a_script(line: &str) -> Option<&str> {
    let line = text_in_the_file(line);
    line.strip_prefix(START_OF_THE_LAST_LINE)
        .or_else(|| line.strip_prefix(START_OF_A_LINE))
}

fn text_in_the_file(line: &str) -> &str {
    if line.starts_with('|') {
        line
    } else {
        text_of_a_line_around(text_after_the_file(line))
    }
}

fn address_of_a_rule(rule: &str) -> Option<String> {
    let rule = rule.trim_matches(NO_BREAK_SPACE);
    let path = rule.trim_start_matches('*');
    let is_after_a_domain = || {
        path.split_once('/')
            .is_some_and(|(start, _)| starts_with_a_domain(start) && !is_a_file(start))
    };
    if path.starts_with('/') || has_scheme(path) {
        Some(path.to_owned())
    } else if path.starts_with('?') {
        Some(format!("/{path}"))
    } else if path != rule {
        None
    } else if is_after_a_domain() {
        Some(format!("http://{path}"))
    } else {
        Some(format!("/{path}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(text: &str) -> Vec<(usize, String)> {
        let lines = with_the_scripts_of_nmap_in_lines(text);
        lines
            .text
            .lines()
            .enumerate()
            .map(|(index, line)| (lines.number_in_the_file(index), line.to_owned()))
            .collect()
    }

    fn numbered(lines: &[(usize, &str)]) -> Vec<(usize, String)> {
        lines
            .iter()
            .map(|(number, line)| (*number, (*line).to_owned()))
            .collect()
    }

    #[test]
    fn every_rule_of_robots_is_a_path_until_the_last_line() {
        let text = "| http-robots.txt: 12 disallowed entries (11 shown)\n\
                    | \n\
                    | relatorio-de-pagamentos.php \n\
                    | /painel/ */sair *.pdf$ ?ordem= *?pagina= \n\
                    |__next/ /conta/ index.php/a www.loja.exemplo/b https://outro.exemplo/nota\n\
                    | maria Abc123\n";
        assert_eq!(
            read(text),
            numbered(&[
                (1, "| http-robots.txt: 12 disallowed entries (11 shown)"),
                (2, "| "),
                (3, "| "),
                (3, "| /relatorio-de-pagamentos.php"),
                (4, "| "),
                (4, "| /painel/"),
                (4, "| /sair"),
                (4, "| /?ordem="),
                (4, "| /?pagina="),
                (5, "| "),
                (5, "| /_next/"),
                (5, "| /conta/"),
                (5, "| /index.php/a"),
                (5, "| http://www.loja.exemplo/b"),
                (5, "| https://outro.exemplo/nota"),
                (6, "| maria Abc123"),
            ])
        );
    }

    #[test]
    fn the_file_of_grep_does_not_hide_the_rules() {
        let header = "nmap.txt:7:| http-robots.txt: 1 disallowed entry ";
        for prefix in ["nmap.txt:8:", "nmap.txt-8-"] {
            assert_eq!(
                read(&format!("{header}\n{prefix}|_/painel/\n/a b")),
                numbered(&[(1, header), (2, "| "), (2, "| /painel/"), (3, "/a b")]),
                "{prefix}"
            );
        }
    }

    #[test]
    fn a_rule_with_the_name_of_a_file_is_not_taken_for_the_file_of_grep() {
        let header = "| http-robots.txt: 2 disallowed entries ";
        assert_eq!(
            read(&format!("{header}\n|_/.env-example admin")),
            numbered(&[
                (1, header),
                (2, "| "),
                (2, "| /.env-example"),
                (2, "| /admin")
            ])
        );
    }

    #[test]
    fn a_line_that_is_not_of_the_rules_stays_whole() {
        for text in [
            "| /painel/ admin",
            "| http-title: 3 disallowed entries\n| maria",
            "| http-robots.txt: 3 disallowed entries \nmaria Abc123",
            "| http-robots.txt: 3 disallowed entries \n|   Abc123 - Valid credentials\n|_maria",
            "| http-robots.txt: 4 disallowed entries \n|_  Login: maria Password: Abc123",
            "| http-robots.txt: 4 disallowed entries \n|_http-title: Painel senha: Abc1/xyz",
            "| http-robots.txt: 5 disallowed entries \n| Requested resource was /a",
            "| http-robots.txt: 5 disallowed entries \n| /a\n|   Abc123 - Valid credentials",
            "| http-robots.txt: 2 disallowed entries \n| admin\n|_login.php",
            "| http-robots.txt: 3 disallowed entries \n|_maria Abc123",
            "| http-robots.txt: 2 disallowed entries \n|_maria Abc123",
            "| http-robots.txt: 1 disallowed entry \n|_maria:Abc1/xyz",
            "| http-robots.txt: 3 disallowed entries \n|_/a /b",
            "| http-robots.txt: 1 disallowed entry \n|_/a /b",
            "| http-robots.txt: 4 disallowed entries \n|_  Abc/xyz - Valid credentials",
            "| http-robots.txt: 2 disallowed entries \n| http-auth: /a\n|_/b",
        ] {
            let lines = Vec::from_iter((1..).zip(text.lines()));
            assert_eq!(read(text), numbered(&lines), "{text}");
        }
    }

    #[test]
    fn the_xml_has_the_lines_of_the_normal_output() {
        let xml = concat!(
            "<nmaprun>\n",
            r#"<port><script id="http-enum" output="&#xa;  /a-&#45;b/: Pasta&#xa;"/>"#,
            r#"<script id="http-robots.txt" output="2 disallowed entries &#xa;/conta/ admin"/>"#,
            r#"<script id="http-title" output="Loja"><elem key="title">Loja</elem></script></port>"#,
            "\n</nmaprun>\n",
        );
        assert_eq!(
            read(xml),
            numbered(&[
                (1, "<nmaprun>"),
                (
                    2,
                    r#"<port><script id="http-enum"/><script id="http-robots.txt"/><script id="http-title"><elem key="title">Loja</elem></script></port>"#,
                ),
                (2, "| http-enum: "),
                (2, "|_  /a--b/: Pasta"),
                (2, "| http-robots.txt: 2 disallowed entries "),
                (2, "| "),
                (2, "| /conta/"),
                (2, "| /admin"),
                (2, "|_http-title: Loja"),
                (3, "</nmaprun>"),
            ])
        );
    }

    #[test]
    fn a_text_without_a_script_of_nmap_stays_whole() {
        let text = "/a\n<script id=\"a\" src=\"/a.js\">\n";
        assert!(matches!(
            with_the_scripts_of_nmap_in_lines(text).text,
            Cow::Borrowed(whole) if whole == text
        ));
        assert_eq!(
            read(text),
            numbered(&[(1, "/a"), (2, "<script id=\"a\" src=\"/a.js\">")])
        );
    }

    #[test]
    fn a_letter_that_nmap_writes_as_bytes_is_undone() {
        for (line, expected) in [
            (r"|   /usu\xC3\xA1rios/: Pasta", "|   /usuários/: Pasta"),
            (r"|_http-title: P\xE1gina", "|_http-title: Página"),
            (r"a.txt:9:| /a\xC3\xA7\xC3\xA3o/", "a.txt:9:| /ação/"),
            (r"<elem>/in\xC3\xADcio</elem>", "<elem>/início</elem>"),
            (
                r"</script><script><elem>/in\xC3\xADcio",
                "</script><script><elem>/início",
            ),
            (
                r"| \x1B \x41 \xc3\xa1 C:\xampp",
                r"| \x1B \x41 \xc3\xa1 C:\xampp",
            ),
            (r"LOJA\xB12maria:Abc123", r"LOJA\xB12maria:Abc123"),
            (
                r"GET /usu\xC3\xA1rios HTTP/1.1",
                r"GET /usu\xC3\xA1rios HTTP/1.1",
            ),
        ] {
            assert_eq!(read(line), numbered(&[(1, expected)]), "{line}");
        }
        assert_eq!(
            read(r#"<script id="a" output="&#xa;/usu\xC3\xA1rios/"/>"#),
            numbered(&[
                (1, r#"<script id="a"/>"#),
                (1, "| a: "),
                (1, "|_/usuários/")
            ])
        );
    }

    #[test]
    fn a_space_without_a_break_does_not_split_a_rule() {
        let header = "| http-robots.txt: 3 disallowed entries ";
        for rules in [
            "|_\u{a0}/minha/ admin /a\u{a0}b/",
            r"|_\xC2\xA0/minha/ admin /a\xC2\xA0b/",
        ] {
            assert_eq!(
                read(&format!("{header}\n{rules}")),
                numbered(&[
                    (1, header),
                    (2, "| "),
                    (2, "| /minha/"),
                    (2, "| /admin"),
                    (2, "| /a\u{a0}b/"),
                ]),
                "{rules}"
            );
        }
    }

    #[test]
    fn the_entities_of_the_xml_are_undone_once() {
        for (output, expected) in [
            ("/a-&#45;b/", "/a--b/"),
            ("/&#xc3;&#xa1;rea &#225;rea", "/área área"),
            ("a&#10;b&#xA;c", "a\nb\nc"),
            ("&lt;a&gt; &quot;b&quot; &apos;c&apos;", "<a> \"b\" 'c'"),
            ("&amp;lt; &amp;#45; &nbsp; &#x110000;", "&lt; &#45; &nbsp; "),
        ] {
            assert_eq!(without_entities(output), expected, "{output}");
        }
    }
}
