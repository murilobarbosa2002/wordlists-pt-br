use std::collections::{BTreeMap, BTreeSet};

use crate::config::Rules;
use crate::record::Record;
use crate::url_terms::TermKind;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RankedTerm {
    pub kind: TermKind,
    pub term: String,
    pub occurrences: usize,
    pub domains: usize,
}

#[must_use]
pub fn rank_terms(records: &[Record], rules: &Rules) -> Vec<RankedTerm> {
    let mut usage: BTreeMap<(TermKind, &str), (usize, BTreeSet<&str>)> = BTreeMap::new();
    for record in records {
        let (occurrences, domains) = usage
            .entry((record.kind, record.term.as_str()))
            .or_default();
        *occurrences += 1;
        domains.insert(record.domain.as_str());
    }
    let mut ranking: Vec<RankedTerm> = usage
        .into_iter()
        .filter(|(_, (occurrences, domains))| {
            *occurrences >= rules.min_occurrences && domains.len() >= rules.min_domains
        })
        .map(|((kind, term), (occurrences, domains))| RankedTerm {
            kind,
            term: term.to_owned(),
            occurrences,
            domains: domains.len(),
        })
        .collect();
    ranking.sort_by(|a, b| {
        b.domains
            .cmp(&a.domains)
            .then(b.occurrences.cmp(&a.occurrences))
            .then(a.kind.cmp(&b.kind))
            .then(a.term.cmp(&b.term))
    });
    ranking
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::rules_for_tests;

    fn path_record(domain: &str, term: &str) -> Record {
        Record {
            domain: domain.into(),
            kind: TermKind::Path,
            term: term.into(),
        }
    }

    #[test]
    fn applies_the_minimums_and_sorts_by_usage() {
        let mut records = Vec::new();
        for domain in ["a.br", "b.br", "c.br"] {
            for _ in 0..2 {
                records.push(path_record(domain, "painel"));
            }
        }
        for domain in ["a.br", "b.br", "c.br", "d.br"] {
            for _ in 0..2 {
                records.push(path_record(domain, "admin"));
            }
        }
        records.push(path_record("a.br", "raro"));
        let ranking = rank_terms(&records, &rules_for_tests());
        let terms: Vec<_> = ranking.iter().map(|ranked| ranked.term.as_str()).collect();
        assert_eq!(terms, ["admin", "painel"]);
        assert_eq!(ranking[0].domains, 4);
    }

    #[test]
    fn a_term_from_a_single_domain_is_left_out() {
        let records: Vec<_> = (0..10)
            .map(|_| path_record("a.br", "intranet-interna"))
            .collect();
        assert_eq!(rank_terms(&records, &rules_for_tests()), Vec::new());
    }
}
