use std::collections::HashSet;

use crate::pii::is_personal_data_in_curated_list;

#[must_use]
pub fn find_problems(bytes: &[u8]) -> Vec<String> {
    let Ok(text) = std::str::from_utf8(bytes) else {
        return vec!["não é UTF-8 válido".into()];
    };
    let mut problems = Vec::new();
    if text.contains('\r') {
        problems.push("contém CR (use quebra de linha LF)".into());
    }
    if !text.is_empty() && !text.ends_with('\n') {
        problems.push("sem quebra de linha no final".into());
    }
    let mut seen = HashSet::new();
    for (index, line) in text.lines().enumerate() {
        let number = index + 1;
        if line.trim().is_empty() {
            problems.push(format!("linha {number}: vazia"));
            continue;
        }
        if line != line.trim() {
            problems.push(format!("linha {number}: espaços nas pontas"));
        }
        if !seen.insert(line) {
            problems.push(format!("linha {number}: duplicada"));
        }
        if is_personal_data_in_curated_list(line) {
            problems.push(format!("linha {number}: parece conter dado pessoal"));
        }
    }
    problems
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_a_good_list_and_an_empty_one() {
        assert_eq!(find_problems(b"painel\nadmin\n"), Vec::<String>::new());
        assert_eq!(find_problems(b""), Vec::<String>::new());
    }

    #[test]
    fn reports_every_format_problem() {
        let problems = find_problems(b"a\n\na\n b\r\nc").join("|");
        assert!(problems.contains("vazia"));
        assert!(problems.contains("duplicada"));
        assert!(problems.contains("espaços"));
        assert!(problems.contains("CR"));
        assert!(problems.contains("sem quebra"));
    }

    #[test]
    fn reports_personal_data_and_encoding() {
        assert!(
            find_problems(b"529.982.247-25\n")
                .join("")
                .contains("dado pessoal")
        );
        assert!(find_problems(&[0xff, 0xfe]).join("").contains("UTF-8"));
    }
}
