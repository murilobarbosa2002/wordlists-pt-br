use std::sync::LazyLock;

use percent_encoding::percent_decode_str;
use regex::{Captures, Regex};

static EMAIL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"[A-Za-z0-9._%+\-]+@[A-Za-z0-9\-]+(\.[A-Za-z0-9\-]+)*\.[A-Za-z]{2,}").unwrap()
});
static NUMBER: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"[0-9][0-9.\-/() ]*[0-9]|[0-9]").unwrap());
static LONG_TOKEN: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[A-Za-z0-9_\-]{32,}").unwrap());

#[allow(clippy::cast_possible_truncation, reason = "n é no máximo 10")]
#[must_use]
pub fn is_valid_cpf(text: &str) -> bool {
    let digits: Vec<u32> = text.chars().filter_map(|c| c.to_digit(10)).collect();
    if digits.len() != 11 || digits.iter().all(|&digit| digit == digits[0]) {
        return false;
    }
    let check_digit = |n: usize| {
        let sum: u32 = digits[..n]
            .iter()
            .zip((2..=n as u32 + 1).rev())
            .map(|(digit, weight)| digit * weight)
            .sum();
        let remainder = (sum * 10) % 11;
        if remainder == 10 { 0 } else { remainder }
    };
    check_digit(9) == digits[9] && check_digit(10) == digits[10]
}

#[must_use]
pub fn is_valid_cnpj(text: &str) -> bool {
    let digits: Vec<u32> = text.chars().filter_map(|c| c.to_digit(10)).collect();
    if digits.len() != 14 || digits.iter().all(|&digit| digit == digits[0]) {
        return false;
    }
    let check_digit = |n: usize| {
        const WEIGHTS: [u32; 13] = [6, 5, 4, 3, 2, 9, 8, 7, 6, 5, 4, 3, 2];
        let sum: u32 = digits[..n]
            .iter()
            .zip(&WEIGHTS[13 - n..])
            .map(|(digit, weight)| digit * weight)
            .sum();
        let remainder = sum % 11;
        if remainder < 2 { 0 } else { 11 - remainder }
    };
    check_digit(12) == digits[12] && check_digit(13) == digits[13]
}

fn looks_like_brazilian_phone(digits: &str) -> bool {
    let without_country_code = match digits.len() {
        12 | 13 if digits.starts_with("55") => &digits[2..],
        10 | 11 => digits,
        _ => return false,
    };
    let has_valid_area_code = without_country_code[..2]
        .parse::<u8>()
        .is_ok_and(|area_code| (11..=99).contains(&area_code) && area_code % 10 != 0);
    let is_landline = without_country_code.len() == 10;
    has_valid_area_code && (is_landline || without_country_code.as_bytes()[2] == b'9')
}

#[must_use]
pub fn contains_document_or_email(text: &str) -> bool {
    is_true_raw_or_decoded(text, |candidate| {
        EMAIL.is_match(candidate)
            || has_number(candidate, |digits| {
                is_valid_cpf(digits) || is_valid_cnpj(digits)
            })
    })
}

#[must_use]
pub fn contains_personal_data(text: &str) -> bool {
    contains_document_or_email(text)
        || is_true_raw_or_decoded(text, |candidate| {
            LONG_TOKEN.is_match(candidate) || has_number(candidate, looks_like_brazilian_phone)
        })
}

fn is_true_raw_or_decoded(text: &str, matches: impl Fn(&str) -> bool) -> bool {
    matches(text) || matches(&percent_decode_str(text).decode_utf8_lossy())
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

#[must_use]
pub fn is_personal_data_in_curated_list(term: &str) -> bool {
    let without_long_names = LONG_TOKEN.replace_all(term, |found: &Captures| {
        if is_made_of_words(&found[0]) {
            String::new()
        } else {
            found[0].to_owned()
        }
    });
    contains_personal_data(&without_long_names)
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

    fn make_cnpj(base: [u32; 12]) -> String {
        const WEIGHTS: [u32; 13] = [6, 5, 4, 3, 2, 9, 8, 7, 6, 5, 4, 3, 2];
        let mut digits = base.to_vec();
        for n in [12usize, 13] {
            let sum: u32 = digits
                .iter()
                .zip(&WEIGHTS[13 - n..])
                .map(|(digit, weight)| digit * weight)
                .sum();
            let remainder = sum % 11;
            digits.push(if remainder < 2 { 0 } else { 11 - remainder });
        }
        digits.iter().map(ToString::to_string).collect()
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
        fn every_valid_cnpj_is_detected(base in proptest::array::uniform12(0u32..10)) {
            let cnpj = make_cnpj(base);
            let is_valid = !is_one_digit_repeated(&cnpj);
            proptest::prop_assert_eq!(is_valid_cnpj(&cnpj), is_valid);
            proptest::prop_assert!(!is_valid_cnpj(&with_another_last_digit(&cnpj)));
            if is_valid {
                let url = format!("/empresa/{cnpj}");
                proptest::prop_assert!(contains_personal_data(&url));
            }
        }
    }
}
