use std::borrow::Cow;
use std::sync::LazyLock;

use percent_encoding::percent_decode_str;
use regex::{Captures, Regex};

const CPF_WEIGHTS: [u32; 10] = [11, 10, 9, 8, 7, 6, 5, 4, 3, 2];
const CNPJ_WEIGHTS: [u32; 13] = [6, 5, 4, 3, 2, 9, 8, 7, 6, 5, 4, 3, 2];
const CHECK_DIGITS: usize = 2;
const CHECK_DIGIT_DIVISOR: u32 = 11;
const LARGEST_DIGIT: u32 = 9;
const COUNTRY_CODE: &str = "55";
const AREA_CODE_LENGTH: usize = 2;
const LANDLINE_WITH_AREA_CODE_LENGTH: usize = 10;
const MOBILE_WITH_AREA_CODE_LENGTH: usize = 11;
const MOBILE_PREFIX: char = '9';
pub const SHORTEST_TOKEN: usize = 32;

static EMAIL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"[A-Za-z0-9._%+\-]+@[A-Za-z0-9\-]+(\.[A-Za-z0-9\-]+)*\.[A-Za-z]{2,}").unwrap()
});
static NUMBER: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"[0-9][0-9.\-/() ]*[0-9]|[0-9]").unwrap());
static CNPJ_FROM_THE_START: LazyLock<Regex> = LazyLock::new(|| {
    let part = |length: usize| format!("[0-9A-Za-z]{{{length}}}");
    let dot = r" ?[.\-_ ] ?";
    let slash = r" ?[/.\-_ ] ?";
    let root = format!("({}|{}{dot}{}{dot}{})", part(8), part(2), part(3), part(3));
    let written_together = format!("{}[0-9]{{2}}", part(12));
    let punctuated = format!("{root}{slash}{}{dot}[0-9]{{2}}", part(4));
    Regex::new(&format!(
        "^({written_together}|{punctuated})([^0-9A-Za-z]|$)"
    ))
    .unwrap()
});
static LONE_CPF: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^[0-9]{3}\.?[0-9]{3}\.?[0-9]{3}-?[0-9]{2}$").unwrap());
static LONE_CNPJ: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^[0-9A-Z]{2}\.?[0-9A-Z]{3}\.?[0-9A-Z]{3}/?[0-9A-Z]{4}-?[0-9]{2}$").unwrap()
});
static LONG_TOKEN: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(&format!(r"[A-Za-z0-9_\-]{{{SHORTEST_TOKEN},}}")).unwrap());

#[must_use]
pub fn is_valid_cpf(text: &str) -> bool {
    let digits: Vec<u32> = text.chars().filter_map(|c| c.to_digit(10)).collect();
    has_valid_check_digits(&digits, &CPF_WEIGHTS)
}

#[must_use]
pub fn is_valid_cnpj(text: &str) -> bool {
    let values: Vec<u32> = text
        .chars()
        .filter(char::is_ascii_alphanumeric)
        .map(|character| u32::from(character.to_ascii_uppercase()) - u32::from('0'))
        .collect();
    has_valid_check_digits(&values, &CNPJ_WEIGHTS)
}

fn has_valid_check_digits(values: &[u32], weights: &[u32]) -> bool {
    let length = weights.len() + 1;
    if values.len() != length || values.iter().all(|&value| value == values[0]) {
        return false;
    }
    (length - CHECK_DIGITS..length).all(|position| {
        let sum: u32 = values[..position]
            .iter()
            .zip(&weights[weights.len() - position..])
            .map(|(value, weight)| value * weight)
            .sum();
        let result = CHECK_DIGIT_DIVISOR - sum % CHECK_DIGIT_DIVISOR;
        values[position] == if result > LARGEST_DIGIT { 0 } else { result }
    })
}

fn looks_like_brazilian_phone(digits: &str) -> bool {
    let without_country_code = digits
        .strip_prefix(COUNTRY_CODE)
        .filter(|rest| rest.len() >= LANDLINE_WITH_AREA_CODE_LENGTH)
        .unwrap_or(digits);
    let Some((area_code, number)) = without_country_code.split_at_checked(AREA_CODE_LENGTH) else {
        return false;
    };
    let has_valid_area_code = !area_code.contains('0');
    let is_landline_or_mobile = match without_country_code.len() {
        LANDLINE_WITH_AREA_CODE_LENGTH => true,
        MOBILE_WITH_AREA_CODE_LENGTH => number.starts_with(MOBILE_PREFIX),
        _ => false,
    };
    has_valid_area_code && is_landline_or_mobile
}

#[must_use]
pub fn contains_document_or_email(text: &str) -> bool {
    contains_document(text) || contains_email(text)
}

#[must_use]
pub fn contains_document(text: &str) -> bool {
    is_true_raw_or_decoded(text, |candidate| {
        has_number(candidate, |digits| {
            is_valid_cpf(digits) || is_valid_cnpj(digits)
        }) || has_cnpj(candidate)
    })
}

#[must_use]
pub fn contains_email(text: &str) -> bool {
    is_true_raw_or_decoded(text, |candidate| EMAIL.is_match(candidate))
}

#[must_use]
pub fn is_only_a_document(text: &str) -> bool {
    (LONE_CPF.is_match(text) && is_valid_cpf(text))
        || (LONE_CNPJ.is_match(text) && is_valid_cnpj(text))
}

#[must_use]
pub fn contains_personal_data(text: &str) -> bool {
    contains_document_or_email(text)
        || is_true_raw_or_decoded(text, |candidate| {
            LONG_TOKEN.is_match(candidate) || has_number(candidate, looks_like_brazilian_phone)
        })
}

fn is_true_raw_or_decoded(text: &str, matches: impl Fn(&str) -> bool) -> bool {
    matches(text) || (text.contains('%') && matches(&percent_decode_str(text).decode_utf8_lossy()))
}

fn has_number(text: &str, matches: impl Fn(&str) -> bool) -> bool {
    NUMBER.find_iter(text).any(|number| {
        let digits: String = number
            .as_str()
            .chars()
            .filter(char::is_ascii_digit)
            .collect();
        matches(&digits)
    })
}

fn has_cnpj(text: &str) -> bool {
    let word_starts = text.char_indices().filter(|&(index, character)| {
        character.is_ascii_alphanumeric() && !text[..index].ends_with(char::is_alphanumeric)
    });
    word_starts
        .filter_map(|(index, _)| CNPJ_FROM_THE_START.find(&text[index..]))
        .any(|found| is_valid_cnpj(found.as_str()))
}

#[must_use]
pub fn contains_cnpj(text: &str) -> bool {
    is_true_raw_or_decoded(text, has_cnpj)
}

#[must_use]
pub fn is_personal_data_in_curated_list(term: &str) -> bool {
    contains_document_or_email(term) || contains_personal_data(&without_long_names(term))
}

#[must_use]
pub fn contains_token_in_curated_list(term: &str) -> bool {
    is_true_raw_or_decoded(&without_long_names(term), |candidate| {
        LONG_TOKEN.is_match(candidate)
    })
}

fn without_long_names(term: &str) -> Cow<'_, str> {
    LONG_TOKEN.replace_all(term, |found: &Captures| {
        if is_made_of_words(&found[0]) {
            String::new()
        } else {
            found[0].to_owned()
        }
    })
}

fn is_made_of_words(name: &str) -> bool {
    const FEWEST_WORDS: usize = 4;
    const LONGEST_CODE: usize = 6;
    let parts: Vec<&str> = name
        .split(['-', '_'])
        .filter(|part| !part.is_empty())
        .collect();
    let codes: Vec<&&str> = parts
        .iter()
        .filter(|part| {
            !part
                .chars()
                .all(|character| character.is_ascii_alphabetic())
        })
        .collect();
    let has_at_most_one_short_code = match codes.as_slice() {
        [] => true,
        [code] => {
            code.len() <= LONGEST_CODE
                && code.starts_with(|character: char| character.is_ascii_alphabetic())
        }
        _ => false,
    };
    let is_split_in_equal_groups = parts.windows(2).all(|pair| pair[0].len() == pair[1].len());
    parts.len() >= FEWEST_WORDS && has_at_most_one_short_code && !is_split_in_equal_groups
}

#[cfg(test)]
mod tests {
    use super::*;

    #[allow(clippy::cast_possible_truncation, reason = "n é no máximo 10")]
    fn make_cpf(base: [u32; 9]) -> String {
        let mut digits = base.to_vec();
        for n in [9usize, 10] {
            let sum: u32 = digits
                .iter()
                .zip((2..=n as u32 + 1).rev())
                .map(|(digit, weight)| digit * weight)
                .sum();
            let remainder = (sum * 10) % 11;
            digits.push(if remainder == 10 { 0 } else { remainder });
        }
        digits.iter().map(ToString::to_string).collect()
    }

    fn make_cnpj(base: &str) -> String {
        const WEIGHTS: [u32; 13] = [6, 5, 4, 3, 2, 9, 8, 7, 6, 5, 4, 3, 2];
        let mut cnpj = base.to_owned();
        for n in [12usize, 13] {
            let sum: u32 = cnpj
                .bytes()
                .zip(&WEIGHTS[13 - n..])
                .map(|(character, weight)| (u32::from(character) - 48) * weight)
                .sum();
            let remainder = sum % 11;
            let digit = if remainder < 2 { 0 } else { 11 - remainder };
            cnpj.push_str(&digit.to_string());
        }
        cnpj
    }

    fn is_one_digit_repeated(number: &str) -> bool {
        number.chars().all(|digit| number.starts_with(digit))
    }

    fn with_another_last_digit(number: &str) -> String {
        let (start, last) = number.split_at(number.len() - 1);
        let last: u32 = last.parse().unwrap();
        format!("{start}{}", (last + 1) % 10)
    }

    #[test]
    fn validates_a_known_cpf() {
        assert!(is_valid_cpf("52998224725"));
        assert!(is_valid_cpf("529.982.247-25"));
        assert!(!is_valid_cpf("52998224724"));
        assert!(!is_valid_cpf("52998224733"));
        assert!(!is_valid_cpf("11111111111"));
    }

    #[test]
    fn validates_a_known_cnpj() {
        assert!(is_valid_cnpj("11222333000181"));
        assert!(!is_valid_cnpj("11222333000182"));
        assert!(!is_valid_cnpj("11222333000190"));
        assert!(!is_valid_cnpj("00000000000000"));
    }

    #[test]
    fn validates_the_example_of_a_cnpj_with_letters() {
        assert!(is_valid_cnpj("12ABC34501DE35"));
        assert!(is_valid_cnpj("12.ABC.345/01DE-35"));
        assert!(is_valid_cnpj("12abc34501de35"));
        assert!(!is_valid_cnpj("12ABC34501DE36"));
        assert!(!is_valid_cnpj("12ABC34501DE45"));
        assert!(!is_valid_cnpj("12ABD34501DE35"));
    }

    #[test]
    fn a_cpf_has_no_letters() {
        assert!(is_valid_cpf("cpf 529.982.247-25"));
        assert!(!is_valid_cpf("52998224A25"));
    }

    #[test]
    fn detects_a_cnpj_with_letters_in_a_url() {
        for text in [
            "empresa/12ABC34501DE35",
            "empresa/12abc34501de35/ficha",
            "empresa/12.ABC.345/01DE-35",
            "empresa/12.ABC.345%2F01DE-35",
            "empresa/12-abc-345-01de-35",
            "empresa/12ABC345/01DE-35",
            "empresa/12.ABC.345 / 01DE - 35",
            "ficha-cadastral-da-empresa-fornecedora-AB.CDE.FGH/0001-95",
            "empresa?cnpj=12ABC34501DE35&pagina=2",
            "ficha_12ABC34501DE35.pdf",
            "12ABC34501DE36/12ABC34501DE35",
        ] {
            assert!(contains_personal_data(text), "{text}");
            assert!(is_personal_data_in_curated_list(text), "{text}");
        }
    }

    #[test]
    fn leaves_alone_what_only_looks_like_a_cnpj_with_letters() {
        for text in [
            "empresa/12ABC34501DE36",
            "empresa/12ABC34501DE359",
            "empresa/12ABC34501DE35F",
            "empresa/12ABC3450/1DE35",
            "produtos/104705",
            "produtos-104705",
            "clientes/104767",
        ] {
            assert!(!contains_personal_data(text), "{text}");
        }
    }

    #[test]
    fn a_cnpj_with_letters_glued_to_another_word_is_not_seen() {
        assert!(!contains_personal_data("empresa/cnpj12ABC34501DE35"));
        assert!(contains_personal_data("empresa/cnpj11222333000181"));
    }

    #[test]
    fn curated_list_rejects_an_email_with_a_long_name() {
        assert!(is_personal_data_in_curated_list(
            "nome-comprido-de-uma-pessoa-inventada@exemplo.com.br"
        ));
    }

    #[test]
    fn detects_email_even_when_encoded() {
        assert!(contains_personal_data("/contato?email=joao@exemplo.com.br"));
        assert!(contains_personal_data(
            "/contato?email=joao%40exemplo.com.br"
        ));
    }

    #[test]
    fn detects_cpf_and_cnpj_with_or_without_punctuation() {
        assert!(contains_personal_data("/cliente/529.982.247-25/boleto"));
        assert!(contains_personal_data("/cliente/52998224725"));
        assert!(contains_personal_data("/empresa/11.222.333/0001-81"));
    }

    #[test]
    fn a_text_that_is_only_a_document_has_nothing_else() {
        for text in [
            "529.982.247-25",
            "52998224725",
            "11.222.333/0001-81",
            "11222333000181",
            "12.ABC.345/01DE-35",
            "12ABC34501DE35",
        ] {
            assert!(is_only_a_document(text), "{text}");
        }
        for text in [
            "",
            "529.982.247-26",
            "11.222.333/0001-82",
            "111.111.111-11",
            "/cpf/52998224725",
            "52998224725/ver",
            "cpf 52998224725",
            "12abc34501de35",
            "PEDIDO-2024-0111",
            "ana@loja.exemplo",
            "/API/31955459002",
            "529.982.247.25",
            "- 10.100.100.180",
            "10.8.0-255.1-254",
            "10.100.100.180",
            "10.100.20.10/24",
            "10.0.0.1-10.0.0.17",
            "192.168.0.5-200",
        ] {
            assert!(!is_only_a_document(text), "{text}");
        }
    }

    #[test]
    fn detects_phone_numbers() {
        assert!(contains_personal_data("/fale?tel=(11) 91234-5678"));
        assert!(contains_personal_data("/fale?tel=5511912345678"));
    }

    #[test]
    fn a_phone_has_an_area_code_and_a_mobile_starts_with_nine() {
        for phone in [
            "1132345678",
            "11912345678",
            "551132345678",
            "5511912345678",
            "5532345678",
            "55912345678",
        ] {
            assert!(looks_like_brazilian_phone(phone), "{phone}");
        }
        for number in [
            "",
            "5",
            "55",
            "912345678",
            "1012345678",
            "0112345678",
            "2012345678",
            "11812345678",
            "551012345678",
            "5511812345678",
            "441132345678",
            "4411912345678",
            "55119123456789",
        ] {
            assert!(!looks_like_brazilian_phone(number), "{number}");
        }
    }

    #[test]
    fn a_token_is_long_from_32_characters_on() {
        assert!(!contains_personal_data(&"k".repeat(31)));
        assert!(contains_personal_data(&"k".repeat(32)));
    }

    #[test]
    fn detects_long_tokens() {
        assert!(contains_personal_data(
            "/sessao/9f86d081884c7d659a2feaa0c55ad015a3bf4f1b2b0b822cd15d6c15b0f00a08"
        ));
    }

    #[test]
    fn curated_list_accepts_long_names_made_of_words() {
        for term in [
            "wc-api/WC_WooMercadoPago_Integration_Webhook",
            "wp-content/plugins/pagarme-payments-for-woocommerce/readme.txt",
            "g5-senior-services/rubi_Synccom_senior_g5_rh_fp_colaboradoresAdmitidos",
            "znuny/get-oauth2-token-by-authorization-code.pl",
        ] {
            assert!(!is_personal_data_in_curated_list(term), "{term}");
            assert!(contains_personal_data(term), "{term}");
        }
    }

    #[test]
    fn curated_list_still_rejects_tokens_and_identifiers() {
        for term in [
            "sessao/9f86d081884c7d659a2feaa0c55ad015a3bf4f1b2b0b822cd15d6c15b0f00a08",
            "download/3f2504e0-4f89-41d3-9a0c-0305e82c3301",
            "convite/kQzRtBvNmLpXsWjHgFdYcUeAoIqTzKxP",
            "reset/a81bc81bdead_4e5dabff90865_1b2f3e9c0d7a",
            "ativar/A1B2C-3D4E5-F6G7H-8J9K0-L1M2N-P3Q4R",
            "ativar/QWERT-YUIOP-ASDFG-HJKLZ-XCVBN-MQWER",
            "pedido/104729-130363-155921-181081-206369",
            "lote/ab12-cd-ef34-gh-ij56-kl-mn78-op-qr90",
            "cliente/52998224725",
            "contato/joao@exemplo.com.br",
            "wc-api/WC_WooMercadoPago_Integration_Webhook/52998224725",
        ] {
            assert!(is_personal_data_in_curated_list(term), "{term}");
        }
    }

    #[test]
    fn leaves_common_urls_alone() {
        assert!(!contains_personal_data(
            "/painel-administrativo/relatorios?pagina=2&ordem=nome"
        ));
        assert!(!contains_personal_data("/produtos/12345"));
        assert!(!contains_personal_data("/api/v1/usuarios"));
    }

    proptest::proptest! {
        #[test]
        fn every_valid_cpf_is_detected(base in proptest::array::uniform9(0u32..10)) {
            let cpf = make_cpf(base);
            let is_valid = !is_one_digit_repeated(&cpf);
            proptest::prop_assert_eq!(is_valid_cpf(&cpf), is_valid);
            proptest::prop_assert!(!is_valid_cpf(&with_another_last_digit(&cpf)));
            if is_valid {
                let url = format!("/cliente/{cpf}");
                proptest::prop_assert!(contains_personal_data(&url));
            }
        }

        #[test]
        fn every_valid_cnpj_is_detected(base in "[0-9]{12}") {
            let cnpj = make_cnpj(&base);
            let is_valid = !is_one_digit_repeated(&cnpj);
            proptest::prop_assert_eq!(is_valid_cnpj(&cnpj), is_valid);
            proptest::prop_assert!(!is_valid_cnpj(&with_another_last_digit(&cnpj)));
            if is_valid {
                let url = format!("/empresa/{cnpj}");
                proptest::prop_assert!(contains_personal_data(&url));
            }
        }

        #[test]
        fn every_valid_cnpj_with_letters_is_detected(base in "[0-9A-Z]{12}") {
            let cnpj = make_cnpj(&base);
            let is_valid = !is_one_digit_repeated(&cnpj);
            proptest::prop_assert_eq!(is_valid_cnpj(&cnpj), is_valid);
            proptest::prop_assert!(!is_valid_cnpj(&with_another_last_digit(&cnpj)));
            if is_valid {
                let masked = format!(
                    "{}.{}.{}/{}-{}",
                    &cnpj[..2], &cnpj[2..5], &cnpj[5..8], &cnpj[8..12], &cnpj[12..]
                );
                for written in [cnpj.clone(), cnpj.to_lowercase(), masked] {
                    let url = format!("/empresa/{written}/ficha");
                    proptest::prop_assert!(contains_personal_data(&url));
                }
            }
        }
    }
}
