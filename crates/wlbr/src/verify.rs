use std::collections::HashSet;
use std::fmt::{Display, Formatter, Result};

use crate::pii::is_personal_data_in_curated_list;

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
        }
    }
}

#[must_use]
pub fn find_problems(bytes: &[u8]) -> Vec<Problem> {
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
        assert_eq!(find_problems(b"painel\nadmin\n"), []);
        assert_eq!(find_problems(b""), []);
    }

    #[test]
    fn reports_every_format_problem() {
        assert_eq!(
            find_problems(b"a\n\na\n b\r\nc"),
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
    fn reports_personal_data_and_encoding() {
        assert_eq!(
            find_problems(b"529.982.247-25\n"),
            [in_line(1, LineProblem::PersonalData)]
        );
        assert_eq!(find_problems(&[0xff, 0xfe]), [Problem::NotUtf8]);
    }

    #[test]
    fn a_blank_line_is_only_empty() {
        assert_eq!(
            find_problems(b"\n  \n\n"),
            [1, 2, 3].map(|number| in_line(number, LineProblem::Empty))
        );
    }

    #[test]
    fn a_line_can_have_more_than_one_problem() {
        assert_eq!(
            find_problems(b"529.982.247-25 \n529.982.247-25 \n"),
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
