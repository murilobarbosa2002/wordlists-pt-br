use std::iter::{once, repeat_n};
use std::ops::Range;
use std::sync::LazyLock;

use regex::Regex;

use crate::target::LoneWord;
use crate::target::base64::decode_base64;
use crate::target::text_in_lines::TextInLines;
use crate::text_decoding::{SAMPLE_LENGTH, decode_file};

const IN_BASE64: &str = "base64=\"true\"";
const NOT_IN_BASE64: &str = "base64=\"false\"";
const CONTROLS_IN_A_TEXT: &str = "\t\n\r\u{c}\u{1b}";
const LETTERS_FOR_EACH_CONTROL: usize = 50;
const ENDS_OF_THE_HEADERS: [&str; 2] = ["\r\n\r\n", "\n\n"];
const START_OF_A_LIMIT: &str = "--";
const FIELD_OF_A_FORM: &str = "form-data;";
const FIELD_WITH_A_FILE: &str = "filename=";
const CONTROLS_IN_ANY_TEXT: usize = 1;

static START_OF_A_MESSAGE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(&format!(
        r#"<(request|response)(?: [a-z]+="[^"<>]*")*? ({IN_BASE64}|{NOT_IN_BASE64})><!\[CDATA\["#
    ))
    .unwrap()
});

pub struct HistoryInLines<'a> {
    pub lines: TextInLines<'a>,
    lines_of_messages: Vec<Range<usize>>,
}

impl HistoryInLines<'_> {
    pub fn lone_word_in(&self, index: usize, lone_word: LoneWord) -> LoneWord {
        let next = self
            .lines_of_messages
            .partition_point(|lines| lines.end <= index);
        match self.lines_of_messages.get(next) {
            Some(lines) if lines.contains(&index) => LoneWord::IsIgnored,
            _ => lone_word,
        }
    }
}

struct TextWithMessages {
    text: String,
    numbers: Vec<usize>,
    line: usize,
}

impl TextWithMessages {
    fn copy(&mut self, text: &str) {
        self.text.push_str(text);
        for _ in text.matches('\n') {
            self.line += 1;
            self.numbers.push(self.line);
        }
    }

    fn add_in_the_same_line(&mut self, text: &str) {
        self.text.push_str(text);
        let breaks = text.matches('\n').count();
        self.numbers.extend(repeat_n(self.line, breaks));
    }

    fn skip(&mut self, text: &str) {
        self.line += text.matches('\n').count();
    }
}

#[derive(Clone, Copy)]
enum Encoding {
    Base64,
    Plain,
}

struct Message {
    encoding: Encoding,
    start: usize,
    content: Range<usize>,
}

pub fn with_the_messages_of_burp(text: &str) -> HistoryInLines<'_> {
    let messages = messages_in(text);
    if messages.is_empty() {
        return HistoryInLines {
            lines: TextInLines::unchanged(text),
            lines_of_messages: Vec::new(),
        };
    }
    let mut read = TextWithMessages {
        text: String::with_capacity(text.len()),
        numbers: vec![1],
        line: 1,
    };
    let mut lines_of_messages = Vec::new();
    let mut position = 0;
    for message in messages {
        read.copy(&text[position..message.start]);
        let first_line = read.numbers.len() - 1;
        let start = &text[message.start..message.content.start];
        let content = &text[message.content.clone()];
        let bytes = match message.encoding {
            Encoding::Base64 => decode_base64(content),
            Encoding::Plain => None,
        };
        if let Some(bytes) = bytes {
            read.copy(&start.replace(IN_BASE64, NOT_IN_BASE64));
            let content_in_text = decode_file(&bytes);
            for part in parts_in_text(&content_in_text) {
                read.add_in_the_same_line(&content_in_text[part]);
            }
            read.skip(content);
        } else {
            read.copy(start);
            let mut end = 0;
            for part in parts_in_text(content) {
                read.skip(&content[end..part.start]);
                read.copy(&content[part.clone()]);
                end = part.end;
            }
            read.skip(&content[end..]);
        }
        lines_of_messages.push(first_line..read.numbers.len());
        position = message.content.end;
    }
    read.copy(&text[position..]);
    HistoryInLines {
        lines: TextInLines::changed(read.text, read.numbers),
        lines_of_messages,
    }
}

fn messages_in(text: &str) -> Vec<Message> {
    let mut starts = START_OF_A_MESSAGE.captures_iter(text).peekable();
    let mut messages = Vec::new();
    while let Some(parts) = starts.next() {
        let (_, [name, encoding]) = parts.extract();
        let Range { start, end } = parts.get_match().range();
        let next = starts
            .peek()
            .map_or(text.len(), |next| next.get_match().start());
        if let Some(length) = text[end..next].find(&format!("]]></{name}>")) {
            messages.push(Message {
                encoding: if encoding == IN_BASE64 {
                    Encoding::Base64
                } else {
                    Encoding::Plain
                },
                start,
                content: end..end + length,
            });
        }
    }
    messages
}

fn parts_in_text(message: &str) -> Vec<Range<usize>> {
    let body = end_of_the_headers(message).unwrap_or(message.len());
    let limits = limits_of_a_form(&message[body..]);
    let Some(first) = limits.first() else {
        let end = if is_a_text(&message[body..]) {
            message.len()
        } else {
            body
        };
        return once(0..end).collect();
    };
    let ends = limits
        .iter()
        .skip(1)
        .map(|limit| body + limit)
        .chain([message.len()]);
    let fields = limits
        .iter()
        .map(|limit| body + limit)
        .zip(ends)
        .map(|(start, end)| start..end_of_the_text(message, start..end));
    once(0..body + first).chain(fields).collect()
}

fn limits_of_a_form(body: &str) -> Vec<usize> {
    let limit = body
        .lines()
        .find(|line| line.starts_with(START_OF_A_LIMIT))
        .filter(|_| body.contains(FIELD_OF_A_FORM));
    limit.map_or_else(Vec::new, |limit| {
        body.match_indices(limit.trim_end())
            .map(|(start, _)| start)
            .collect()
    })
}

fn end_of_the_text(message: &str, part: Range<usize>) -> usize {
    let field = &message[part.clone()];
    match end_of_the_headers(field) {
        Some(body) if field[..body].contains(FIELD_WITH_A_FILE) && !is_a_text(&field[body..]) => {
            part.start + body
        }
        _ => part.end,
    }
}

fn end_of_the_headers(text: &str) -> Option<usize> {
    ENDS_OF_THE_HEADERS
        .iter()
        .filter_map(|end| Some(text.find(end)? + end.len()))
        .min()
}

fn is_a_text(body: &str) -> bool {
    let sample = || body.chars().take(SAMPLE_LENGTH);
    let controls = sample()
        .filter(|character| {
            character.is_ascii_control() && !CONTROLS_IN_A_TEXT.contains(*character)
        })
        .count();
    controls <= CONTROLS_IN_ANY_TEXT || controls * LETTERS_FOR_EACH_CONTROL <= sample().count()
}

#[cfg(test)]
mod tests {
    use super::*;

    const REQUEST: &str = "POST /entrar HTTP/1.1\nHost: loja.exemplo\n\nusuario=ana&senha=Abc123";
    const REQUEST_IN_BASE64: &str =
        "UE9TVCAvZW50cmFyIEhUVFAvMS4xCkhvc3Q6IGxvamEuZXhlbXBsbwoKdXN1YXJpbz1hbmEmc2VuaGE9QWJjMTIz";

    fn read(text: &str) -> Vec<(usize, String)> {
        let lines = with_the_messages_of_burp(text).lines;
        lines
            .text
            .lines()
            .enumerate()
            .map(|(index, line)| (lines.number_in_the_file(index), line.to_owned()))
            .collect()
    }

    fn message(name: &str, is_in_base64: &str, content: &str) -> String {
        format!("<{name} base64=\"{is_in_base64}\"><![CDATA[{content}]]></{name}>")
    }

    #[test]
    fn a_message_in_base64_has_the_lines_of_the_plain_one() {
        let text = format!(
            "<item>\n{}\n</item>",
            message("request", "true", REQUEST_IN_BASE64)
        );
        let plain = format!("<item>\n{}\n</item>", message("request", "false", REQUEST));
        let expected = [1, 2, 2, 2, 2, 3];
        let lines: Vec<(usize, String)> = expected
            .into_iter()
            .zip(plain.lines().map(str::to_owned))
            .collect();
        assert_eq!(read(&text), lines);
        assert_eq!(with_the_messages_of_burp(&plain).lines.text, plain);
    }

    #[test]
    fn a_message_in_base64_can_have_many_lines() {
        let (start, end) = REQUEST_IN_BASE64.split_at(40);
        let text = message("request", "true", &format!("{start}\r\n{end}")) + "\n/a";
        let lines = read(&text);
        assert_eq!(lines.last(), Some(&(3, "/a".to_owned())));
        assert_eq!(lines.len(), REQUEST.lines().count() + 1);
    }

    #[test]
    fn a_body_that_is_not_text_is_skipped() {
        let headers = "HTTP/1.1 200 OK\r\nLocation: https://loja.exemplo/a\r\n\r\n";
        let image = "\u{89}PNG\r\n\0\0/Abc/xyz\n--b";
        for name in ["request", "response"] {
            let text = message(name, "false", &format!("{headers}{image}")) + "\n/c";
            assert_eq!(
                with_the_messages_of_burp(&text).lines.text,
                message(name, "false", headers) + "\n/c"
            );
            assert_eq!(read(&text).last(), Some(&(7, "/c".to_owned())));
        }
        for body in [
            format!("ação\t\u{1b}[32m\n<p>\u{b}\u{b}{}</p>", "/a".repeat(60)),
            "arquivo=a\0.png&senha=Abc123".to_owned(),
        ] {
            let text = message("response", "false", &format!("{headers}{body}"));
            assert_eq!(with_the_messages_of_burp(&text).lines.text, text);
        }
    }

    #[test]
    fn only_the_file_of_a_form_is_skipped() {
        let start = "POST /foto HTTP/1.1\r\n\r\n\
                     --Limite\r\nContent-Disposition: form-data; name=\"foto\"; filename=\"a.png\"\r\n\r\n";
        let image = "\u{89}PNG\r\n\0\0/Abc/xyz\r\n";
        let end = "--Limite\r\nContent-Disposition: form-data; name=\"senha\"\r\n\r\nAbc123\r\n--Limite--\r\n";
        let with_the_image = message("request", "false", &format!("{start}{image}{end}"));
        let text = format!("{with_the_image}\n/c");
        assert_eq!(
            with_the_messages_of_burp(&text).lines.text,
            message("request", "false", &format!("{start}{end}")) + "\n/c"
        );
        assert_eq!(read(&text).last(), Some(&(14, "/c".to_owned())));
        let with_a_text = message("request", "false", &format!("{start}/a\r\n{end}"));
        assert_eq!(
            with_the_messages_of_burp(&with_a_text).lines.text,
            with_a_text
        );
        let without_a_file = with_the_image.replace("; filename=\"a.png\"", "");
        assert_eq!(
            with_the_messages_of_burp(&without_a_file).lines.text,
            without_a_file
        );
        for before in ["\r\n", "This is a multi-part message\r\n"] {
            let after = "HTTP/1.1\r\n\r\n";
            let [with_the_image, expected] = [&with_the_image, &format!("{start}{end}")]
                .map(|text| text.replace(after, &format!("{after}{before}")));
            assert_eq!(
                with_the_messages_of_burp(&with_the_image).lines.text,
                message("request", "false", &expected)
            );
        }
    }

    #[test]
    fn a_message_without_an_end_does_not_hide_the_next_one() {
        let whole = message("request", "true", REQUEST_IN_BASE64);
        let read_whole = message("request", "false", REQUEST);
        for cut in [
            "<request base64=\"true\"><![CDATA[UE9T\n",
            "<response base64=\"false\"><![CDATA[HTTP/1.1 200 OK\n\n\0\0\n",
        ] {
            assert_eq!(
                with_the_messages_of_burp(&format!("{cut}{whole}{cut}"))
                    .lines
                    .text,
                format!("{cut}{read_whole}{cut}")
            );
        }
    }

    #[test]
    fn the_request_of_the_scanner_has_another_attribute() {
        let text = message("request method=\"POST\"", "true", REQUEST_IN_BASE64)
            .replace("</request method=\"POST\">", "</request>");
        assert_eq!(read(&text).len(), REQUEST.lines().count());
    }

    #[test]
    fn what_is_not_a_whole_message_stays() {
        for text in [
            "/a\n/b\n".to_owned(),
            message("request", "true", "n\u{e3}o \u{e9} base64"),
            message("comment", "true", REQUEST_IN_BASE64),
            "<request base64=\"true\"><![CDATA[UE9T".to_owned(),
            "<request base64=\"true\"></request>\n/a".to_owned(),
        ] {
            assert_eq!(with_the_messages_of_burp(&text).lines.text, text);
        }
    }
}
