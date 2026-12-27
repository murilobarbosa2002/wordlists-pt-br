use std::collections::HashSet;

use crate::directives::{Directive, UnknownDirective, directives_in};
use crate::terms::{TermKind, parse_terms};
use crate::variations::{Plural, variations};

const CUTS: [(&str, usize); 2] = [("-top10k", 10_000), ("-top1k", 1_000)];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Expansion {
    Literal,
    Variations(Plural),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HandwrittenTerm {
    pub term: String,
    pub expansion: Expansion,
}

pub fn parse_handwritten(text: &str) -> Result<Vec<HandwrittenTerm>, UnknownDirective> {
    let mut expansion = Expansion::Variations(Plural::Add);
    for directive in directives_in(text)? {
        expansion = match (directive, expansion) {
            (Directive::Literal, _) | (_, Expansion::Literal) => Expansion::Literal,
            (Directive::NoPlural, Expansion::Variations(_)) => Expansion::Variations(Plural::Skip),
        };
    }
    Ok(parse_terms(text)
        .into_iter()
        .map(|term| HandwrittenTerm { term, expansion })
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
        add(match (kind, entry.expansion) {
            (TermKind::Path, Expansion::Variations(_)) => entry.term.to_lowercase(),
            (TermKind::Path, Expansion::Literal) | (TermKind::Parameter, _) => entry.term.clone(),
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
            })
            .collect()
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
