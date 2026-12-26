use std::collections::HashSet;

use unicode_normalization::UnicodeNormalization;
use unicode_normalization::char::is_combining_mark;

use crate::url_terms::TermKind;

const TOP_1K: usize = 1_000;
const TOP_10K: usize = 10_000;

fn fold_accents(text: &str) -> String {
    text.nfd()
        .filter(|character| !is_combining_mark(*character))
        .collect::<String>()
        .to_lowercase()
}

#[must_use]
pub fn pluralize(word: &str) -> Option<String> {
    const WORDS_IN_AO_THAT_TAKE_S: [&str; 6] = ["cidadao", "orgao", "irmao", "mao", "pao", "chao"];
    const WORDS_WITHOUT_PLURAL: [&str; 15] = [
        "banner",
        "newsletter",
        "enem",
        "iptu",
        "danfe",
        "sefaz",
        "ibge",
        "esocial",
        "nfse",
        "nfce",
        "educacenso",
        "cadunico",
        "cepim",
        "sisu",
        "rreo",
    ];
    if WORDS_WITHOUT_PLURAL.contains(&word) {
        return None;
    }
    if word.chars().count() <= 3 || !word.chars().all(|c| c.is_ascii_lowercase()) {
        return None;
    }
    if word.ends_with('s') {
        return None;
    }
    if WORDS_IN_AO_THAT_TAKE_S.contains(&word) {
        return Some(format!("{word}s"));
    }
    let stem_without = |n: usize| &word[..word.len() - n];
    if word.ends_with("ao") {
        return Some(format!("{}oes", stem_without(2)));
    }
    if word.ends_with('m') {
        return Some(format!("{}ns", stem_without(1)));
    }
    if word.ends_with("or") || word.ends_with('z') {
        return Some(format!("{word}es"));
    }
    if word.ends_with(['a', 'e', 'o', 'u', 'n']) {
        return Some(format!("{word}s"));
    }
    if ["al", "el", "ol", "ul"]
        .iter()
        .any(|ending| word.ends_with(ending))
    {
        return Some(format!("{}is", stem_without(1)));
    }
    None
}

#[must_use]
pub fn variations(term: &str, kind: TermKind, has_plural: bool) -> Vec<String> {
    let folded = fold_accents(term);
    let mut variations = vec![folded.clone()];
    match kind {
        TermKind::Path => {
            for separator in ['-', '_'] {
                if folded.contains(separator) {
                    variations.push(folded.replace(separator, "-"));
                    variations.push(folded.replace(separator, "_"));
                    variations.push(folded.replace(separator, ""));
                }
            }
            if has_plural {
                variations.extend(pluralize(&folded));
            }
        }
        TermKind::Parameter => {
            if folded.contains('_') {
                let mut parts = folded.split('_').filter(|part| !part.is_empty());
                let mut camel_case = parts.next().unwrap_or_default().to_owned();
                for part in parts {
                    let mut characters = part.chars();
                    if let Some(first) = characters.next() {
                        camel_case.extend(first.to_uppercase());
                        camel_case.push_str(characters.as_str());
                    }
                }
                variations.push(camel_case);
                variations.push(folded.replace('_', ""));
            }
        }
    }
    variations
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HandwrittenTerm {
    pub term: String,
    pub has_plural: bool,
    pub is_literal: bool,
}

#[must_use]
pub fn parse_handwritten(text: &str) -> Vec<HandwrittenTerm> {
    let has_directive = |directive: &str| text.lines().any(|line| line.trim() == directive);
    let has_plural = !has_directive("#! no-plural");
    let is_literal = has_directive("#! literal");
    parse_terms(text)
        .into_iter()
        .map(|term| HandwrittenTerm {
            term,
            has_plural,
            is_literal,
        })
        .collect()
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
            TermKind::Path if !entry.is_literal => entry.term.to_lowercase(),
            TermKind::Path | TermKind::Parameter => entry.term.clone(),
        });
    }
    for entry in handwritten.iter().filter(|entry| !entry.is_literal) {
        for variation in variations(&entry.term, kind, entry.has_plural) {
            add(variation);
        }
    }
    list
}

#[must_use]
pub fn versions_by_suffix(list: &[String]) -> Vec<(&'static str, &[String])> {
    let mut versions = vec![("", list)];
    for (suffix, limit) in [("-top10k", TOP_10K), ("-top1k", TOP_1K)] {
        if list.len() > limit {
            versions.push((suffix, &list[..limit]));
        }
    }
    versions
}

#[must_use]
pub fn parse_terms(text: &str) -> Vec<String> {
    text.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(str::to_owned)
        .collect()
}

#[must_use]
pub fn to_file_content(terms: &[String]) -> String {
    if terms.is_empty() {
        return String::new();
    }
    let mut content = terms.join("\n");
    content.push('\n');
    content
}

#[cfg(test)]
mod tests {
    use super::*;

    fn handwritten(terms: &[&str], has_plural: bool) -> Vec<HandwrittenTerm> {
        terms
            .iter()
            .map(|term| HandwrittenTerm {
                term: (*term).to_owned(),
                has_plural,
                is_literal: false,
            })
            .collect()
    }

    #[test]
    fn brands_and_english_words_get_no_plural() {
        let brands = parse_handwritten("#! no-plural\ncielo\ngetnet\n");
        assert!(brands.iter().all(|entry| !entry.has_plural));
        let list = build_list(&brands, TermKind::Path);
        assert_eq!(list, ["cielo", "getnet"]);
        assert_eq!(pluralize("banner"), None);
        assert_eq!(pluralize("enem"), None);
        assert!(parse_handwritten("boleto\n")[0].has_plural);
    }

    #[test]
    fn handwritten_terms_come_first_then_variations() {
        let list = build_list(
            &handwritten(&["relatório", "nota-fiscal"], true),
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
    fn plural_follows_portuguese_rules() {
        let cases = [
            ("cupom", "cupons"),
            ("promocao", "promocoes"),
            ("vendedor", "vendedores"),
            ("hospital", "hospitais"),
            ("nivel", "niveis"),
            ("cidadao", "cidadaos"),
            ("produto", "produtos"),
        ];
        for (singular, expected) in cases {
            assert_eq!(pluralize(singular).as_deref(), Some(expected), "{singular}");
        }
        for word in ["cep", "pedidos", "sala-virtual", "pix", "iss"] {
            assert_eq!(pluralize(word), None, "{word}");
        }
    }

    #[test]
    fn parameters_get_camel_case_and_no_plural() {
        let parameter = variations("pedido_id", TermKind::Parameter, true);
        assert!(parameter.contains(&"pedidoId".to_owned()));
        assert!(parameter.contains(&"pedidoid".to_owned()));
        assert!(!variations("cpf", TermKind::Parameter, true).contains(&"cpfs".to_owned()));
        assert!(variations("produto", TermKind::Path, true).contains(&"produtos".to_owned()));
    }

    #[test]
    fn handwritten_parameters_keep_their_case() {
        let parameters = build_list(&handwritten(&["idProduto"], true), TermKind::Parameter);
        assert_eq!(parameters.first().map(String::as_str), Some("idProduto"));
        let paths = build_list(&handwritten(&["Painel"], false), TermKind::Path);
        assert_eq!(paths, ["painel"]);
    }

    #[test]
    fn parameters_have_no_hyphen_variant() {
        let parameter = variations("pedido_id", TermKind::Parameter, true);
        assert!(!parameter.contains(&"pedido-id".to_owned()));
    }

    #[test]
    fn electronic_invoice_acronyms_have_no_plural() {
        for acronym in ["nfse", "nfce"] {
            assert_eq!(pluralize(acronym), None, "{acronym}");
        }
    }

    #[test]
    fn verbs_and_system_names_have_no_plural() {
        for word in [
            "pagar",
            "receber",
            "agendar",
            "falabr",
            "cadunico",
            "cepim",
            "educacenso",
            "sisu",
            "rreo",
        ] {
            assert_eq!(pluralize(word), None, "{word}");
        }
        assert_eq!(pluralize("vendedor").as_deref(), Some("vendedores"));
        assert_eq!(pluralize("matriz").as_deref(), Some("matrizes"));
    }

    #[test]
    fn literal_files_keep_case_and_get_no_variations() {
        let source =
            parse_handwritten("#! literal\n_next/static\nswagger/v1/Swagger.json\nwp-admin\n");
        let list = build_list(&source, TermKind::Path);
        assert_eq!(
            list,
            ["_next/static", "swagger/v1/Swagger.json", "wp-admin"]
        );
    }

    #[test]
    fn term_repeated_outside_a_literal_file_still_gets_variations() {
        let mut source = parse_handwritten("#! literal\nminha-conta\n");
        source.extend(parse_handwritten("minha-conta\n"));
        let list = build_list(&source, TermKind::Path);
        assert_eq!(list, ["minha-conta", "minha_conta", "minhaconta"]);
    }

    #[test]
    fn never_repeats_a_term() {
        let list = build_list(&handwritten(&["painel", "Painel"], true), TermKind::Path);
        let mut unique = list.clone();
        unique.sort();
        unique.dedup();
        assert_eq!(list.len(), unique.len());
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

    #[test]
    fn no_terms_make_an_empty_file() {
        assert_eq!(to_file_content(&[]), "");
        assert_eq!(to_file_content(&["a".into(), "b".into()]), "a\nb\n");
    }

    #[test]
    fn parsing_terms_skips_comments() {
        assert_eq!(parse_terms("# c\n\nboleto\n  pix \n"), ["boleto", "pix"]);
    }
}
