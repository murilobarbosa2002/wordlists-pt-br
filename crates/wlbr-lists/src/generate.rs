use std::collections::HashSet;

use wlbr::terms::TermKind;
use wlbr::variations::{Plural, variations};

use crate::directives::{Directive, UnknownDirective, directives_in};
use crate::term_lines::parse_terms;

const CUTS: [(&str, usize); 2] = [("-top10k", 10_000), ("-top1k", 1_000)];
const MOST_FIRST_PASS_TERMS: usize = 150;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Expansion {
    Literal,
    Variations(Plural),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    Common,
    Technology,
    Action,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HandwrittenTerm {
    pub term: String,
    pub expansion: Expansion,
    pub role: Role,
}

impl HandwrittenTerm {
    fn as_path(&self) -> String {
        match self.expansion {
            Expansion::Variations(_) => self.term.to_lowercase(),
            Expansion::Literal => self.term.clone(),
        }
    }
}

pub fn parse_handwritten(text: &str) -> Result<Vec<HandwrittenTerm>, UnknownDirective> {
    let mut expansion = Expansion::Variations(Plural::Add);
    let mut role = Role::Common;
    for directive in directives_in(text)? {
        match directive {
            Directive::Literal => expansion = Expansion::Literal,
            Directive::NoPlural if expansion == Expansion::Literal => {}
            Directive::NoPlural => expansion = Expansion::Variations(Plural::Skip),
            Directive::Action => role = Role::Action,
            Directive::Technology if role == Role::Action => {}
            Directive::Technology => role = Role::Technology,
        }
    }
    Ok(parse_terms(text)
        .into_iter()
        .map(|term| HandwrittenTerm {
            term,
            expansion,
            role,
        })
        .collect())
}

#[must_use]
pub fn build_list(handwritten: &[HandwrittenTerm], kind: TermKind) -> Vec<String> {
    let mut seen = HashSet::new();
    let mut list = Vec::new();
    let mut add = |term: String| {
        let term = term.trim().to_owned();
        if !term.is_empty() && seen.insert(term.clone()) {
            list.push(term);
        }
    };
    for entry in handwritten {
        add(match kind {
            TermKind::Path => entry.as_path(),
            TermKind::Parameter => entry.term.clone(),
        });
    }
    for entry in handwritten {
        if let Expansion::Variations(plural) = entry.expansion {
            for variation in variations(&entry.term, kind, plural) {
                add(variation);
            }
        }
    }
    list
}

#[must_use]
pub fn build_first_pass(handwritten: &[HandwrittenTerm], list: &[String]) -> Option<Vec<String>> {
    if list.len() <= MOST_FIRST_PASS_TERMS {
        return None;
    }
    let actions: HashSet<String> = terms_with(handwritten, Role::Action)
        .map(|term| term.to_lowercase())
        .collect();
    let mut seen = HashSet::new();
    let mut new_terms = |role: Role, limit: usize| -> Vec<String> {
        terms_with(handwritten, role)
            .filter(|term| !actions.contains(&term.to_lowercase()) && seen.insert(term.clone()))
            .take(limit)
            .collect()
    };
    let technology = new_terms(Role::Technology, MOST_FIRST_PASS_TERMS);
    let mut first_pass = new_terms(Role::Common, MOST_FIRST_PASS_TERMS - technology.len());
    first_pass.extend(technology);
    Some(first_pass)
}

fn terms_with(handwritten: &[HandwrittenTerm], role: Role) -> impl Iterator<Item = String> + '_ {
    handwritten
        .iter()
        .filter(move |entry| entry.role == role)
        .map(HandwrittenTerm::as_path)
}

#[must_use]
pub fn versions_by_suffix(list: &[String]) -> Vec<(&'static str, &[String])> {
    let mut versions = vec![("", list)];
    for (suffix, limit) in CUTS {
        if list.len() > limit {
            versions.push((suffix, &list[..limit]));
        }
    }
    versions
}

#[must_use]
pub fn unused_cuts(list: &[String]) -> Vec<&'static str> {
    CUTS.into_iter()
        .filter(|(_, limit)| list.len() <= *limit)
        .map(|(suffix, _)| suffix)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn handwritten(terms: &[&str], plural: Plural) -> Vec<HandwrittenTerm> {
        terms
            .iter()
            .map(|term| HandwrittenTerm {
                term: (*term).to_owned(),
                expansion: Expansion::Variations(plural),
                role: Role::Common,
            })
            .collect()
    }

    fn vocabulary(files: &[&str]) -> Vec<HandwrittenTerm> {
        files
            .iter()
            .flat_map(|text| parse_handwritten(text).unwrap())
            .collect()
    }

    fn first_pass(files: &[&str]) -> Vec<String> {
        let handwritten = vocabulary(files);
        let list = build_list(&handwritten, TermKind::Path);
        build_first_pass(&handwritten, &list).unwrap()
    }

    fn numbered(name: &str, total: usize) -> String {
        let terms: Vec<String> = (1..=total)
            .map(|number| format!("{name}{number}"))
            .collect();
        terms.join("\n")
    }

    #[test]
    fn the_first_pass_ends_with_every_technology_name() {
        let core = format!("#! no-plural\n{}", numbered("nucleo", 200));
        let technology = format!("#! literal\n#! technology\n{}", numbered("Marca", 95));
        let list = first_pass(&[&core, &technology]);
        assert_eq!(list.len(), 150);
        assert_eq!(list[..2], ["nucleo1", "nucleo2"]);
        assert_eq!(list[54..56], ["nucleo55", "Marca1"]);
        assert_eq!(list[149], "Marca95");
    }

    #[test]
    fn the_first_pass_never_has_an_action() {
        let core = format!("#! no-plural\nlogin\nLogout\n{}", numbered("nucleo", 200));
        let technology = "#! literal\n#! technology\nwp-admin\nlogout\nLogout.aspx\n";
        let actions = "#! literal\n#! action\nLogout\nexcluir\nlogout.aspx\n";
        let list = first_pass(&[&core, actions, technology]);
        assert_eq!(list[..2], ["login", "nucleo1"]);
        assert_eq!(list[149], "wp-admin");
        for action in ["logout", "Logout", "excluir", "Logout.aspx"] {
            assert!(!list.iter().any(|term| term == action), "{action}");
        }
    }

    #[test]
    fn the_first_pass_never_repeats_a_term() {
        let core = format!(
            "#! no-plural\nadmin\nAdmin\nswagger\n{}",
            numbered("nucleo", 200)
        );
        let technology = "#! literal\n#! technology\nswagger\n.env\n";
        let list = first_pass(&[&core, technology]);
        assert_eq!(list.len(), 150);
        assert_eq!(list[..2], ["admin", "nucleo1"]);
        assert_eq!(list[148..], ["swagger", ".env"]);
    }

    #[test]
    fn too_many_technology_names_fill_the_first_pass() {
        let core = format!("#! no-plural\n{}", numbered("nucleo", 200));
        let technology = format!("#! literal\n#! technology\n{}", numbered("Marca", 151));
        let list = first_pass(&[&core, &technology]);
        assert_eq!(list.len(), 150);
        assert_eq!(
            (list[0].as_str(), list[149].as_str()),
            ("Marca1", "Marca150")
        );
    }

    #[test]
    fn a_short_list_has_no_first_pass() {
        for (terms, exists) in [(150, false), (151, true)] {
            let handwritten = vocabulary(&[&format!("#! literal\n{}", numbered("nucleo", terms))]);
            let list = build_list(&handwritten, TermKind::Path);
            assert_eq!(list.len(), terms);
            assert_eq!(build_first_pass(&handwritten, &list).is_some(), exists);
        }
    }

    #[test]
    fn an_action_file_stays_out_even_when_it_is_also_marked_as_technology() {
        for directives in ["#! action\n#! technology", "#! technology\n#! action"] {
            let source = parse_handwritten(&format!("{directives}\nexcluir\n")).unwrap();
            assert_eq!(source[0].role, Role::Action);
        }
    }

    #[test]
    fn brands_get_no_plural() {
        let brands = parse_handwritten("#! no-plural\ncielo\ngetnet\n").unwrap();
        let without_plural = Expansion::Variations(Plural::Skip);
        assert!(brands.iter().all(|entry| entry.expansion == without_plural));
        let list = build_list(&brands, TermKind::Path);
        assert_eq!(list, ["cielo", "getnet"]);
        assert_eq!(
            parse_handwritten("boleto\n").unwrap()[0].expansion,
            Expansion::Variations(Plural::Add)
        );
    }

    #[test]
    fn handwritten_terms_come_first_then_variations() {
        let list = build_list(
            &handwritten(&["relatório", "nota-fiscal"], Plural::Add),
            TermKind::Path,
        );
        assert_eq!(
            list,
            [
                "relatório",
                "nota-fiscal",
                "relatorio",
                "relatorios",
                "nota_fiscal",
                "notafiscal"
            ]
        );
    }

    #[test]
    fn handwritten_parameters_keep_their_case() {
        let parameters = build_list(
            &handwritten(&["idProduto"], Plural::Add),
            TermKind::Parameter,
        );
        assert_eq!(parameters.first().map(String::as_str), Some("idProduto"));
        let paths = build_list(&handwritten(&["Painel"], Plural::Skip), TermKind::Path);
        assert_eq!(paths, ["painel"]);
    }

    #[test]
    fn literal_files_keep_case_and_get_no_variations() {
        let source =
            parse_handwritten("#! literal\n_next/static\nswagger/v1/Swagger.json\nwp-admin\n")
                .unwrap();
        let list = build_list(&source, TermKind::Path);
        assert_eq!(
            list,
            ["_next/static", "swagger/v1/Swagger.json", "wp-admin"]
        );
    }

    #[test]
    fn a_literal_parameter_gets_no_variations() {
        let source = parse_handwritten("#! literal\npedido_id\n").unwrap();
        assert_eq!(build_list(&source, TermKind::Parameter), ["pedido_id"]);
    }

    #[test]
    fn literal_wins_when_a_file_has_both_directives() {
        for directives in ["#! no-plural\n#! literal", "#! literal\n#! no-plural"] {
            let source = parse_handwritten(&format!("{directives}\nwp-Admin\n")).unwrap();
            assert_eq!(build_list(&source, TermKind::Path), ["wp-Admin"]);
        }
    }

    #[test]
    fn term_repeated_outside_a_literal_file_still_gets_variations() {
        let mut source = parse_handwritten("#! literal\nminha-conta\n").unwrap();
        source.extend(parse_handwritten("minha-conta\n").unwrap());
        let list = build_list(&source, TermKind::Path);
        assert_eq!(list, ["minha-conta", "minha_conta", "minhaconta"]);
    }

    #[test]
    fn never_repeats_a_term() {
        let list = build_list(
            &handwritten(&["painel", "Painel"], Plural::Add),
            TermKind::Path,
        );
        let mut unique = list.clone();
        unique.sort();
        unique.dedup();
        assert_eq!(list.len(), unique.len());
    }

    #[test]
    fn a_cut_is_either_written_or_unused() {
        let list: Vec<String> = (0..=10_000).map(|number| number.to_string()).collect();
        for (terms, unused) in [
            (1_000, vec!["-top10k", "-top1k"]),
            (1_001, vec!["-top10k"]),
            (10_000, vec!["-top10k"]),
            (10_001, vec![]),
        ] {
            assert_eq!(unused_cuts(&list[..terms]), unused);
            let written = versions_by_suffix(&list[..terms]).len() - 1;
            assert_eq!(written + unused.len(), 2);
        }
    }

    #[test]
    fn a_cut_exists_only_above_its_limit() {
        let list: Vec<String> = (0..=10_000).map(|number| number.to_string()).collect();
        let sizes = |terms: usize| -> Vec<(&str, usize)> {
            versions_by_suffix(&list[..terms])
                .into_iter()
                .map(|(suffix, version)| {
                    assert_eq!(version, &list[..version.len()]);
                    (suffix, version.len())
                })
                .collect()
        };
        assert_eq!(sizes(1_000), [("", 1_000)]);
        assert_eq!(sizes(1_001), [("", 1_001), ("-top1k", 1_000)]);
        assert_eq!(sizes(10_000), [("", 10_000), ("-top1k", 1_000)]);
        assert_eq!(
            sizes(10_001),
            [("", 10_001), ("-top10k", 10_000), ("-top1k", 1_000)]
        );
    }
}
