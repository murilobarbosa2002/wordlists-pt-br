use unicode_normalization::UnicodeNormalization;
use unicode_normalization::char::is_combining_mark;

use crate::terms::TermKind;

const SHORTEST_WORD_WITH_PLURAL: usize = 4;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Plural {
    Add,
    Skip,
}

#[must_use]
pub fn variations(term: &str, kind: TermKind, plural: Plural) -> Vec<String> {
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
            if plural == Plural::Add {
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

fn pluralize(word: &str) -> Option<String> {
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
    if word.chars().count() < SHORTEST_WORD_WITH_PLURAL
        || !word.chars().all(|c| c.is_ascii_lowercase())
    {
        return None;
    }
    if word.ends_with('s') {
        return None;
    }
    if WORDS_IN_AO_THAT_TAKE_S.contains(&word) {
        return Some(format!("{word}s"));
    }
    if let Some(stem) = word.strip_suffix("ao") {
        return Some(format!("{stem}oes"));
    }
    if let Some(stem) = word.strip_suffix('m') {
        return Some(format!("{stem}ns"));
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
        return word.strip_suffix('l').map(|stem| format!("{stem}is"));
    }
    None
}

fn fold_accents(text: &str) -> String {
    text.nfd()
        .filter(|character| !is_combining_mark(*character))
        .collect::<String>()
        .to_lowercase()
}

#[cfg(test)]
mod tests {
    use super::*;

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
    fn english_words_and_acronyms_have_no_plural() {
        assert_eq!(pluralize("banner"), None);
        assert_eq!(pluralize("enem"), None);
    }

    #[test]
    fn a_word_needs_four_letters_to_get_a_plural() {
        assert_eq!(pluralize("rua"), None);
        assert_eq!(pluralize("nota").as_deref(), Some("notas"));
    }

    #[test]
    fn parameters_get_camel_case_and_no_plural() {
        let parameter = variations("pedido_id", TermKind::Parameter, Plural::Add);
        assert!(parameter.contains(&"pedidoId".to_owned()));
        assert!(parameter.contains(&"pedidoid".to_owned()));
        assert!(!variations("cpf", TermKind::Parameter, Plural::Add).contains(&"cpfs".to_owned()));
        assert!(
            variations("produto", TermKind::Path, Plural::Add).contains(&"produtos".to_owned())
        );
    }

    #[test]
    fn parameters_have_no_hyphen_variant() {
        let parameter = variations("pedido_id", TermKind::Parameter, Plural::Add);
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
}
