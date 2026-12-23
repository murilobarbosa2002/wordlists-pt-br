//! Detecção de dados pessoais em URLs e termos.
//!
//! O filtro é deliberadamente conservador: na dúvida, descarta. Descartar um termo útil custa pouco;
//! deixar passar um dado pessoal viola os termos do Internet Archive e a LGPD.

use std::sync::LazyLock;

use percent_encoding::percent_decode_str;
use regex::Regex;

static EMAIL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"[A-Za-z0-9._%+\-]+@[A-Za-z0-9\-]+(\.[A-Za-z0-9\-]+)*\.[A-Za-z]{2,}").unwrap()
});
static NUMERO: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"[0-9][0-9.\-/() ]*[0-9]|[0-9]").unwrap());
static TOKEN_LONGO: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[A-Za-z0-9_\-]{32,}").unwrap());

#[allow(clippy::cast_possible_truncation)] // n é no máximo 10
/// Valida um CPF (11 dígitos, dígitos verificadores corretos, não repetido).
#[must_use]
pub fn cpf_valido(digitos: &str) -> bool {
    let d: Vec<u32> = digitos.chars().filter_map(|c| c.to_digit(10)).collect();
    if d.len() != 11 || d.iter().all(|&x| x == d[0]) {
        return false;
    }
    let dv = |n: usize| {
        let soma: u32 = d[..n]
            .iter()
            .zip((2..=n as u32 + 1).rev())
            .map(|(a, p)| a * p)
            .sum();
        let resto = (soma * 10) % 11;
        if resto == 10 { 0 } else { resto }
    };
    dv(9) == d[9] && dv(10) == d[10]
}

/// Valida um CNPJ numérico (14 dígitos, dígitos verificadores corretos, não repetido).
#[must_use]
pub fn cnpj_valido(digitos: &str) -> bool {
    let d: Vec<u32> = digitos.chars().filter_map(|c| c.to_digit(10)).collect();
    if d.len() != 14 || d.iter().all(|&x| x == d[0]) {
        return false;
    }
    let dv = |n: usize| {
        const PESOS: [u32; 13] = [6, 5, 4, 3, 2, 9, 8, 7, 6, 5, 4, 3, 2];
        let soma: u32 = d[..n]
            .iter()
            .zip(&PESOS[13 - n..])
            .map(|(a, p)| a * p)
            .sum();
        let resto = soma % 11;
        if resto < 2 { 0 } else { 11 - resto }
    };
    dv(12) == d[12] && dv(13) == d[13]
}

/// Telefone brasileiro: 10 ou 11 dígitos com DDD válido (e 9 após o DDD nos de 11),
/// com ou sem o prefixo 55.
fn telefone_provavel(digitos: &str) -> bool {
    let sem_pais = match digitos.len() {
        12 | 13 if digitos.starts_with("55") => &digitos[2..],
        10 | 11 => digitos,
        _ => return false,
    };
    let ddd_ok = sem_pais[..2]
        .parse::<u8>()
        .is_ok_and(|n| (11..=99).contains(&n) && n % 10 != 0);
    ddd_ok && (sem_pais.len() == 10 || sem_pais.as_bytes()[2] == b'9')
}

/// Devolve `true` se o texto (URL, caminho, query ou termo) contém algo que parece dado pessoal:
/// e-mail, CPF ou CNPJ válidos, telefone brasileiro ou token longo (hash, chave, sessão).
///
/// O texto é decodificado de percent-encoding antes da checagem, para pegar `%40` no lugar de `@`.
#[must_use]
pub fn contem_dado_pessoal(texto: &str) -> bool {
    let decodificado = percent_decode_str(texto).decode_utf8_lossy();
    for t in [texto, decodificado.as_ref()] {
        if EMAIL.is_match(t) || TOKEN_LONGO.is_match(t) {
            return true;
        }
        for m in NUMERO.find_iter(t) {
            let digitos: String = m.as_str().chars().filter(char::is_ascii_digit).collect();
            if cpf_valido(&digitos) || cnpj_valido(&digitos) || telefone_provavel(&digitos) {
                return true;
            }
        }
    }
    false
}

#[cfg(test)]
pub(crate) mod testes {
    use super::*;

    /// Gera um CPF válido a partir de 9 dígitos-base (para testes).
    #[allow(clippy::cast_possible_truncation)] // n é no máximo 10
    pub fn gerar_cpf(base: [u32; 9]) -> String {
        let mut d = base.to_vec();
        for n in [9usize, 10] {
            let soma: u32 = d
                .iter()
                .zip((2..=n as u32 + 1).rev())
                .map(|(a, p)| a * p)
                .sum();
            let r = (soma * 10) % 11;
            d.push(if r == 10 { 0 } else { r });
        }
        d.iter().map(ToString::to_string).collect()
    }

    /// Gera um CNPJ válido a partir de 12 dígitos-base (para testes).
    pub fn gerar_cnpj(base: [u32; 12]) -> String {
        const PESOS: [u32; 13] = [6, 5, 4, 3, 2, 9, 8, 7, 6, 5, 4, 3, 2];
        let mut d = base.to_vec();
        for n in [12usize, 13] {
            let soma: u32 = d.iter().zip(&PESOS[13 - n..]).map(|(a, p)| a * p).sum();
            let r = soma % 11;
            d.push(if r < 2 { 0 } else { 11 - r });
        }
        d.iter().map(ToString::to_string).collect()
    }

    #[test]
    fn cpf_conhecido_e_validado() {
        assert!(cpf_valido("52998224725"));
        assert!(cpf_valido("529.982.247-25"));
        assert!(!cpf_valido("52998224724"));
        assert!(!cpf_valido("11111111111"));
    }

    #[test]
    fn cnpj_conhecido_e_validado() {
        assert!(cnpj_valido("11222333000181"));
        assert!(!cnpj_valido("11222333000182"));
        assert!(!cnpj_valido("00000000000000"));
    }

    #[test]
    fn detecta_email_inclusive_codificado() {
        assert!(contem_dado_pessoal("/contato?email=joao@exemplo.com.br"));
        assert!(contem_dado_pessoal("/contato?email=joao%40exemplo.com.br"));
    }

    #[test]
    fn detecta_cpf_e_cnpj_formatados_ou_nao() {
        assert!(contem_dado_pessoal("/cliente/529.982.247-25/boleto"));
        assert!(contem_dado_pessoal("/cliente/52998224725"));
        assert!(contem_dado_pessoal("/empresa/11.222.333/0001-81"));
    }

    #[test]
    fn detecta_telefone() {
        assert!(contem_dado_pessoal("/fale?tel=(11) 91234-5678"));
        assert!(contem_dado_pessoal("/fale?tel=5511912345678"));
    }

    #[test]
    fn detecta_token_longo() {
        assert!(contem_dado_pessoal(
            "/sessao/9f86d081884c7d659a2feaa0c55ad015a3bf4f1b2b0b822cd15d6c15b0f00a08"
        ));
    }

    #[test]
    fn nao_marca_urls_comuns() {
        assert!(!contem_dado_pessoal(
            "/painel-administrativo/relatorios?pagina=2&ordem=nome"
        ));
        assert!(!contem_dado_pessoal("/produtos/12345"));
        assert!(!contem_dado_pessoal("/api/v1/usuarios"));
    }

    proptest::proptest! {
        #[test]
        fn cpf_valido_sempre_detectado(base in proptest::array::uniform9(0u32..10)) {
            let cpf = gerar_cpf(base);
            if cpf_valido(&cpf) {
                let url = format!("/cliente/{cpf}");
                proptest::prop_assert!(contem_dado_pessoal(&url));
            }
        }

        #[test]
        fn cnpj_valido_sempre_detectado(base in proptest::array::uniform12(0u32..10)) {
            let cnpj = gerar_cnpj(base);
            if cnpj_valido(&cnpj) {
                let url = format!("/empresa/{cnpj}");
                proptest::prop_assert!(contem_dado_pessoal(&url));
            }
        }
    }
}
