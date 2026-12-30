use std::collections::HashSet;
use std::fmt::{Display, Formatter, Result};

use wlbr::pii::is_personal_data_in_curated_list;

use crate::directives::{describe_unknown_directive, is_unknown_directive};
use crate::term_lines::is_comment;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ListKind {
    Vocabulary,
    Ready,
    Combined,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Problem {
    NotUtf8,
    CarriageReturn,
    NoFinalLineBreak,
    InLine { number: usize, problem: LineProblem },
}

#[derive(Debug, PartialEq, Eq)]
pub enum LineProblem {
    Empty,
    SpacesAround,
    Duplicate,
    PersonalData,
    Comment,
    UnknownDirective,
    NotPlainAscii,
    SpaceInside,
    FullAddress,
    SlashAtAnEnd,
}

impl Display for Problem {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> Result {
        match self {
            Self::NotUtf8 => write!(formatter, "não é UTF-8 válido"),
            Self::CarriageReturn => write!(formatter, "contém CR (use quebra de linha LF)"),
            Self::NoFinalLineBreak => write!(formatter, "sem quebra de linha no final"),
            Self::InLine { number, problem } => write!(formatter, "linha {number}: {problem}"),
        }
    }
}

impl Display for LineProblem {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> Result {
        match self {
            Self::Empty => write!(formatter, "vazia"),
            Self::SpacesAround => write!(formatter, "espaços nas pontas"),
            Self::Duplicate => write!(formatter, "duplicada"),
            Self::PersonalData => write!(formatter, "parece conter dado pessoal"),
            Self::Comment => write!(formatter, "começa por #, e esta lista não tem comentários"),
            Self::UnknownDirective => write!(formatter, "{}", describe_unknown_directive()),
            Self::NotPlainAscii => write!(
                formatter,
                "tem acento, ou um caractere invisível ou fora do ASCII"
            ),
            Self::SpaceInside => write!(formatter, "tem espaço no meio"),
            Self::FullAddress => write!(formatter, "tem ://; escreva só o termo, sem o endereço"),
            Self::SlashAtAnEnd => write!(formatter, "tem barra no começo ou no fim"),
        }
    }
}

#[must_use]
pub fn find_problems(bytes: &[u8], kind: ListKind) -> Vec<Problem> {
    let Ok(text) = std::str::from_utf8(bytes) else {
        return vec![Problem::NotUtf8];
    };
    let mut problems = Vec::new();
    if text.contains('\r') {
        problems.push(Problem::CarriageReturn);
    }
    if !text.is_empty() && !text.ends_with('\n') {
        problems.push(Problem::NoFinalLineBreak);
    }
    let mut seen = HashSet::new();
    for (index, line) in text.lines().enumerate() {
        let number = index + 1;
        let mut report = |problem| problems.push(Problem::InLine { number, problem });
        if line.trim().is_empty() {
            report(LineProblem::Empty);
            continue;
        }
        if line != line.trim() {
            report(LineProblem::SpacesAround);
        }
        if !seen.insert(line) {
            report(LineProblem::Duplicate);
        }
        if is_personal_data_in_curated_list(line) {
            report(LineProblem::PersonalData);
        }
        find_format_problems(line.trim(), kind)
            .into_iter()
            .for_each(report);
    }
    problems
}

fn find_format_problems(line: &str, kind: ListKind) -> Vec<LineProblem> {
    match kind {
        ListKind::Combined => Vec::new(),
        ListKind::Vocabulary if is_unknown_directive(line) => vec![LineProblem::UnknownDirective],
        ListKind::Vocabulary if is_comment(line) => Vec::new(),
        ListKind::Ready if is_comment(line) => vec![LineProblem::Comment],
        ListKind::Vocabulary | ListKind::Ready => find_term_problems(line),
    }
}

fn find_term_problems(term: &str) -> Vec<LineProblem> {
    let mut problems = Vec::new();
    if !term
        .chars()
        .all(|character| character.is_ascii_graphic() || character.is_whitespace())
    {
        problems.push(LineProblem::NotPlainAscii);
    }
    if term.contains(char::is_whitespace) {
        problems.push(LineProblem::SpaceInside);
    }
    if term.contains("://") {
        problems.push(LineProblem::FullAddress);
    }
    if term.starts_with('/') || term.ends_with('/') {
        problems.push(LineProblem::SlashAtAnEnd);
    }
    problems
}

#[cfg(test)]
mod tests {
    use super::*;

    fn in_line(number: usize, problem: LineProblem) -> Problem {
        Problem::InLine { number, problem }
    }

    #[test]
    fn accepts_a_good_list_and_an_empty_one() {
        assert_eq!(find_problems(b"painel\nadmin\n", ListKind::Ready), []);
        assert_eq!(find_problems(b"", ListKind::Ready), []);
    }

    #[test]
    fn reports_every_problem_of_the_file_and_of_the_lines() {
        assert_eq!(
            find_problems(b"a\n\na\n b\r\nc", ListKind::Ready),
            [
                Problem::CarriageReturn,
                Problem::NoFinalLineBreak,
                in_line(2, LineProblem::Empty),
                in_line(3, LineProblem::Duplicate),
                in_line(4, LineProblem::SpacesAround),
            ]
        );
    }

    #[test]
    fn reports_a_term_that_cannot_be_appended_to_a_url() {
        let list = "relatório\nmeu painel\nhttps://loja.exemplo\n/admin\nadmin/\nnota-fiscal\nerror\u{1f}_log\n";
        for kind in [ListKind::Vocabulary, ListKind::Ready] {
            assert_eq!(
                find_problems(list.as_bytes(), kind),
                [
                    in_line(1, LineProblem::NotPlainAscii),
                    in_line(2, LineProblem::SpaceInside),
                    in_line(3, LineProblem::FullAddress),
                    in_line(4, LineProblem::SlashAtAnEnd),
                    in_line(5, LineProblem::SlashAtAnEnd),
                    in_line(7, LineProblem::NotPlainAscii),
                ]
            );
        }
        assert_eq!(find_problems(list.as_bytes(), ListKind::Combined), []);
    }

    #[test]
    fn a_comment_is_refused_in_a_ready_list() {
        let list = "# Saúde, com https://exemplo/\n#! literal\npaciente\n".as_bytes();
        assert_eq!(find_problems(list, ListKind::Vocabulary), []);
        assert_eq!(find_problems(list, ListKind::Combined), []);
        assert_eq!(
            find_problems(list, ListKind::Ready),
            [
                in_line(1, LineProblem::Comment),
                in_line(2, LineProblem::Comment)
            ]
        );
    }

    #[test]
    fn a_misspelled_directive_is_reported_in_the_vocabulary() {
        let list = b"#! literal\n#!literal\n# literal\npainel\n";
        assert_eq!(
            find_problems(list, ListKind::Vocabulary),
            [in_line(2, LineProblem::UnknownDirective)]
        );
    }

    #[test]
    fn personal_data_is_reported_in_every_kind_of_list() {
        for kind in [ListKind::Vocabulary, ListKind::Ready, ListKind::Combined] {
            let problems = find_problems(b"# 529.982.247-25\npainel\n52998224725\n", kind);
            for number in [1, 3] {
                assert!(
                    problems.contains(&in_line(number, LineProblem::PersonalData)),
                    "{kind:?}, linha {number}"
                );
            }
        }
    }

    #[test]
    fn the_basic_rules_apply_to_every_kind_of_list() {
        for kind in [ListKind::Vocabulary, ListKind::Ready, ListKind::Combined] {
            assert_eq!(
                find_problems(b"painel\n\npainel\r\nnota", kind),
                [
                    Problem::CarriageReturn,
                    Problem::NoFinalLineBreak,
                    in_line(2, LineProblem::Empty),
                    in_line(3, LineProblem::Duplicate),
                ]
            );
        }
    }

    #[test]
    fn the_exact_path_of_a_product_is_accepted() {
        let list = b"Corpore.Net/Login.aspx\nindex.php?route=a/b&c=1\n.git/HEAD\n@vite/client\n";
        assert_eq!(find_problems(list, ListKind::Ready), []);
    }

    #[test]
    fn reports_personal_data_and_encoding() {
        assert_eq!(
            find_problems(b"529.982.247-25\n", ListKind::Ready),
            [in_line(1, LineProblem::PersonalData)]
        );
        assert_eq!(
            find_problems(&[0xff, 0xfe], ListKind::Ready),
            [Problem::NotUtf8]
        );
    }

    #[test]
    fn a_blank_line_is_only_empty() {
        assert_eq!(
            find_problems(b"\n  \n\n", ListKind::Ready),
            [1, 2, 3].map(|number| in_line(number, LineProblem::Empty))
        );
    }

    #[test]
    fn a_line_can_have_more_than_one_problem() {
        assert_eq!(
            find_problems(b"529.982.247-25 \n529.982.247-25 \n", ListKind::Ready),
            [
                in_line(1, LineProblem::SpacesAround),
                in_line(1, LineProblem::PersonalData),
                in_line(2, LineProblem::SpacesAround),
                in_line(2, LineProblem::Duplicate),
                in_line(2, LineProblem::PersonalData),
            ]
        );
    }
}
