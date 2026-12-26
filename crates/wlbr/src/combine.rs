use std::collections::HashSet;

use crate::pii::contains_personal_data;

#[must_use]
pub fn combine(sources: &[String]) -> Vec<String> {
    let mut seen = HashSet::new();
    sources
        .iter()
        .flat_map(|source| source.lines())
        .map(|line| line.trim().trim_matches('/'))
        .filter(|term| !term.is_empty() && !term.contains(is_blank_or_invisible))
        .filter(|term| !contains_personal_data(term))
        .filter(|term| seen.insert((*term).to_owned()))
        .map(str::to_owned)
        .collect()
}

fn is_blank_or_invisible(character: char) -> bool {
    character.is_whitespace()
        || character.is_control()
        || matches!(character, '\u{200b}'..='\u{200f}' | '\u{feff}')
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sources(lists: &[&str]) -> Vec<String> {
        lists.iter().map(|list| (*list).to_owned()).collect()
    }

    #[test]
    fn keeps_source_order_and_the_first_occurrence() {
        let combined = combine(&sources(&[
            "login\npainel\n",
            "images\nlogin\n",
            "painel\nuau\n",
        ]));
        assert_eq!(combined, ["login", "painel", "images", "uau"]);
    }

    #[test]
    fn keeps_terms_that_differ_only_in_case() {
        assert_eq!(
            combine(&sources(&["admin\n", "Admin\n"])),
            ["admin", "Admin"]
        );
    }

    #[test]
    fn trims_outer_slashes_and_drops_blank_lines() {
        assert_eq!(
            combine(&sources(&["/admin/\n\n", "/\nweb/app\n"])),
            ["admin", "web/app"]
        );
    }

    #[test]
    fn drops_terms_with_invisible_characters() {
        assert_eq!(
            combine(&sources(&["error\u{1f}_log\n\u{200e}\nok\n"])),
            ["ok"]
        );
    }

    #[test]
    fn drops_terms_with_inner_whitespace_or_personal_data() {
        let combined = combine(&sources(&[
            "my files\njoao@exemplo.com.br\n529.982.247-25\nok\n",
        ]));
        assert_eq!(combined, ["ok"]);
    }
}
