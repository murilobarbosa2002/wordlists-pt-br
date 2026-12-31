use std::borrow::Cow;
use std::sync::LazyLock;

use regex::{Captures, Regex};

const LETTERS_THAT_MOVE_THE_CURSOR: &str = "A-Hdf";
const CODE: &str = r"(?:
    \x1b \[ [0-?]* [\ -/]* [@-~]
    | \x1b [\ -/]* [0-?]
    | \x1b [\ -/]+ [@-~]
    | \x1b \] (?: [0-79] | [0-9]{2,} ) ; [^\x07\x1b\n]* (?: \x07 | \x1b \\ )
    | [\x0e\x0f]
)";
const WRITTEN_ESCAPE: &str = r"(?:
    \\{1,2} (?: u001[Bb] | u\{1[Bb]\} | x1[Bb] | 0?033 | [Ee] )
    | \#033
    | `e
    | \^\[
)";
const WRITTEN_BELL: &str = r"(?: \\{1,2} (?: u0007 | x07 | a ) | \#007 | \^G )";
const CARRIAGE_RETURN: &str = r"(?: \r | \\r )";

static TERMINAL_CODE: LazyLock<Regex> = LazyLock::new(|| {
    let written_move =
        format!(r"{WRITTEN_ESCAPE} \[ (?: [0-9;]+ [{LETTERS_THAT_MOVE_THE_CURSOR}] | H )");
    let written_code = format!(
        r"(?:
            {WRITTEN_ESCAPE} \[ (?: [0-9;]* [mK] | [0-9]* J | \?[0-9]+ [hl] )
            | {WRITTEN_ESCAPE} \(B
            | {WRITTEN_ESCAPE} \] (?: [0-79] | [0-9]{{2,}} ) ; [^\\\n]*? {WRITTEN_BELL}
            | \\{{1,2}} (?: u001[Bb] | x1[Bb] ) [=>78]
        )"
    );
    Regex::new(&format!(
        r#"(?xm)
        (?<start> ^ | ["'] ) {CARRIAGE_RETURN}*
            (?: (?: {CODE} | {written_move} | {written_code} ) {CARRIAGE_RETURN}* )+
        | (?<gap> \x1b \[ [0-9;]* [{LETTERS_THAT_MOVE_THE_CURSOR}] | {written_move} )
        | {CODE}
        | {written_code}
        "#
    ))
    .unwrap()
});

pub fn without_terminal_codes(text: &str) -> Cow<'_, str> {
    TERMINAL_CODE.replace_all(text, |code: &Captures| {
        let gap = code.name("gap").map(|_| " ");
        let start = code.name("start").map(|start| start.as_str());
        gap.or(start).unwrap_or_default().to_owned()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_colors_leave_and_the_text_stays_together() {
        for text in [
            "\x1b[32mGET\x1b[0m /painel",
            "\x1b[mGET\x1b[K /painel",
            "G\x1b[01;31m\x1b[KE\x1b[m\x1b[KT /painel",
            "\x1b[38;5;208mGET\x1b[39m /painel",
            "GET\x1b[38:2::255:0:0m /painel",
            "GET\x1b(B\x1b[m /painel",
            "GET\x1b[m\x0f /painel",
            "GET\x0e /painel",
            "GET /painel\x1b[?25h",
            "GET /painel\x1b[2 q",
            "GET /painel\x1b[2J",
            "GET\x1b= /painel\x1b>",
            "\x1b7GET /painel\x1b8",
            "GET /painel\x1b]0;ana@maquina: ~\x07",
            "GET /painel\x1b]133;A\x1b\\",
        ] {
            assert_eq!(without_terminal_codes(text), "GET /painel", "{text:?}");
        }
    }

    #[test]
    fn a_written_color_leaves_too() {
        for escape in [
            r"\u001b", r"\u001B", r"\\u001b", r"\u{1b}", r"\x1b", r"\x1B", r"\033", r"\0033",
            r"\e", r"\E", "#033", "`e", "^[",
        ] {
            for code in ["[32m", "[1;32m", "[m", "[K", "[2K", "[2J", "[?25l", "(B"] {
                let text = format!("GE{escape}{code}T /painel");
                assert_eq!(without_terminal_codes(&text), "GET /painel", "{text}");
            }
        }
    }

    #[test]
    fn a_code_that_moves_the_cursor_separates_what_is_around_it() {
        for letter in ["A", "B", "C", "D", "E", "F", "G", "H", "d", "f"] {
            for text in [
                format!("GET\x1b[{letter}/painel"),
                format!("GET\x1b[2;5{letter}/painel"),
                format!(r"GET\u001b[2;5{letter}/painel"),
            ] {
                assert_eq!(without_terminal_codes(&text), "GET /painel", "{text:?}");
            }
        }
        assert_eq!(without_terminal_codes(r"GET\033[H/painel"), "GET /painel");
    }

    #[test]
    fn a_line_starts_where_its_first_codes_end() {
        for text in [
            "\x1b[2K\x1b[1Ga.txt:3:b\n\x1b[1;1H\x1b[32mc",
            "\r\x1b[2K\ra.txt:3:b\n\x1b[?25l\x1b[5Gc",
            "\x1b]0;ana@maquina\x07\x1b[1Ga.txt:3:b\n\x1b[Hc",
            "\x1b[?1h\x1b=\ra.txt:3:b\n\x1b[Kc",
            "^[[2K^[[1Ga.txt:3:b\n#033[1;1Hc",
        ] {
            assert_eq!(without_terminal_codes(text), "a.txt:3:b\nc", "{text:?}");
        }
    }

    #[test]
    fn a_quoted_text_starts_where_its_first_codes_end() {
        for text in [
            r#"{"log":"\u001b[1G\u001b[0Ka.txt:3:b\n"}"#,
            r#"{"log":"\r\u001b[2K\u001b[1Ga.txt:3:b\n"}"#,
            r#"{"log":"\u001b[?1h\u001b=\ra.txt:3:b\u001b>\n"}"#,
            r#"{"log":"\u001b]0;ana@maquina: ~\u0007a.txt:3:b\n"}"#,
            "{\"log\":\"\x1b[2K\x1b[1Ga.txt:3:b\\n\"}",
        ] {
            let expected = r#"{"log":"a.txt:3:b\n"}"#;
            assert_eq!(without_terminal_codes(text), expected, "{text:?}");
        }
        for text in [
            r"'\x1b[2K\x1b[1Gb'",
            r"'\x1b7b\x1b8'",
            r"'\x1b]2;a\x07b'",
            r"'\033]2;a\ab'",
            "'^[]2;a^Gb'",
            "'#033]2;a#007b'",
        ] {
            assert_eq!(without_terminal_codes(text), "'b'", "{text}");
        }
    }

    #[test]
    fn what_only_looks_like_a_code_stays() {
        for text in [
            "a[0m",
            "rate(a[5m])",
            "\x1b]8;;https://loja.exemplo/a\x1b\\a",
            r"C:\e\x1b\033 C:\E7\e8 ^[78] ^[]0;a]",
            r"\e[abc] \e[A-Z] ^[[0-9]+m ^[[a-m]",
            r"\u001a[0m",
            r"LOJA\maria",
        ] {
            assert_eq!(without_terminal_codes(text), text, "{text:?}");
        }
        assert_eq!(
            without_terminal_codes(r"LOJA\\\x1b[31mmaria"),
            r"LOJA\maria"
        );
    }

    #[test]
    fn a_text_without_codes_is_not_copied() {
        assert!(matches!(
            without_terminal_codes("GET /painel"),
            Cow::Borrowed(_)
        ));
    }
}
