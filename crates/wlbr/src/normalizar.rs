//! Normalização e filtro de termos.

use std::sync::LazyLock;

use percent_encoding::percent_decode_str;
use regex::Regex;
use unicode_normalization::UnicodeNormalization;

use crate::config::{Regras, Stoplist};

static DATA: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\d{4}-\d{2}-\d{2}|\d{2}-\d{2}-\d{4}").unwrap());
static UUID: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"[0-9a-f]{8}-?[0-9a-f]{4}-?[0-9a-f]{4}-?[0-9a-f]{4}-?[0-9a-f]{12}").unwrap()
});
static HEX_LONGO: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^[0-9a-f]{16,}$").unwrap());
static CARACTERES: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^[a-z0-9_.\-]+$").unwrap());

/// Minúsculas, sem acentos (decomposição NFD sem marcas combinantes).
#[must_use]
pub fn dobrar_acentos(texto: &str) -> String {
    texto
        .nfd()
        .filter(|c| !unicode_normalization::char::is_combining_mark(*c))
        .collect::<String>()
        .to_lowercase()
}

/// Normaliza um termo e aplica as regras de corte. Devolve `None` se o termo deve ser descartado.
///
/// A função é idempotente: normalizar o resultado devolve o mesmo resultado.
#[must_use]
pub fn normalizar_termo(bruto: &str, regras: &Regras, stoplist: &Stoplist) -> Option<String> {
    let decodificado = percent_decode_str(bruto).decode_utf8_lossy();
    let termo = dobrar_acentos(decodificado.trim());

    let tamanho = termo.chars().count();
    if tamanho < regras.min_tamanho || tamanho > regras.max_tamanho {
        return None;
    }
    if !CARACTERES.is_match(&termo) {
        return None;
    }
    if termo.chars().filter(char::is_ascii_digit).count() > regras.max_digitos {
        return None;
    }
    if DATA.is_match(&termo) || UUID.is_match(&termo) || HEX_LONGO.is_match(&termo) {
        return None;
    }
    if termo.split('-').filter(|p| !p.is_empty()).count() >= regras.max_palavras_slug {
        return None;
    }
    if regras.ignorar.iter().any(|i| i == &termo)
        || stoplist.termos.iter().any(|t| t == &termo)
        || stoplist.sufixos.iter().any(|s| termo.ends_with(s.as_str()))
    {
        return None;
    }
    Some(termo)
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::config::regras_de_teste;

    fn stop() -> Stoplist {
        Stoplist::de_texto("janeiro\n.jpg\n")
    }

    fn norm(s: &str) -> Option<String> {
        normalizar_termo(s, &regras_de_teste(), &stop())
    }

    #[test]
    fn remove_acento_e_caixa() {
        assert_eq!(norm("Relatórios").as_deref(), Some("relatorios"));
        assert_eq!(norm("relat%C3%B3rios").as_deref(), Some("relatorios"));
    }

    #[test]
    fn descarta_ids_datas_hashes_e_uuids() {
        assert_eq!(norm("12345"), None);
        assert_eq!(norm("2024-03-12"), None);
        assert_eq!(norm("a1b2c3d4e5f60718"), None);
        assert_eq!(norm("123e4567-e89b-12d3-a456-426614174000"), None);
    }

    #[test]
    fn descarta_slugs_de_titulo() {
        assert_eq!(norm("prefeitura-anuncia-novo-hospital"), None);
        assert_eq!(norm("nota-fiscal").as_deref(), Some("nota-fiscal"));
    }

    #[test]
    fn aplica_stoplist_cms_e_extensoes() {
        assert_eq!(norm("Janeiro"), None);
        assert_eq!(norm("wp-content"), None);
        assert_eq!(norm("foto.jpg"), None);
    }

    #[test]
    fn descarta_tamanho_e_caracteres_invalidos() {
        assert_eq!(norm("a"), None);
        assert_eq!(norm("com espaco"), None);
        assert_eq!(norm(&"a".repeat(31)), None);
    }

    proptest::proptest! {
        #[test]
        fn normalizacao_e_idempotente(s in "\\PC{0,40}") {
            if let Some(uma) = norm(&s) {
                proptest::prop_assert_eq!(norm(&uma), Some(uma));
            }
        }
    }
}
