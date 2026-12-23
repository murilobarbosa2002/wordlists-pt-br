//! Extração de termos (segmentos de caminho e nomes de parâmetro) de uma URL.
//!
//! Só devolve nomes. Valores de parâmetro e a URL completa nunca saem daqui.

use percent_encoding::percent_decode_str;
use url::Url;

/// Tipo de termo extraído.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Tipo {
    Caminho,
    Parametro,
}

impl Tipo {
    #[must_use]
    pub fn como_str(self) -> &'static str {
        match self {
            Tipo::Caminho => "caminho",
            Tipo::Parametro => "parametro",
        }
    }

    #[must_use]
    pub fn de_str(s: &str) -> Option<Self> {
        match s {
            "caminho" => Some(Tipo::Caminho),
            "parametro" => Some(Tipo::Parametro),
            _ => None,
        }
    }
}

/// Extrai os termos de uma URL. URLs inválidas ou sem host devolvem lista vazia.
#[must_use]
pub fn extrair(url: &str) -> Vec<(Tipo, String)> {
    let url = if url.contains("://") {
        url.to_owned()
    } else {
        format!("http://{url}")
    };
    let Ok(parsed) = Url::parse(&url) else {
        return Vec::new();
    };
    let mut termos = Vec::new();
    if let Some(segmentos) = parsed.path_segments() {
        for s in segmentos.filter(|s| !s.is_empty()) {
            termos.push((
                Tipo::Caminho,
                percent_decode_str(s).decode_utf8_lossy().into_owned(),
            ));
        }
    }
    for (nome, _valor) in parsed.query_pairs() {
        if !nome.is_empty() {
            termos.push((Tipo::Parametro, nome.into_owned()));
        }
    }
    termos
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn extrai_caminho_e_parametros_sem_valores() {
        let t = extrair("https://exemplo.gov.br/painel/relatorios?pagina=2&ordem=nome");
        assert_eq!(
            t,
            vec![
                (Tipo::Caminho, "painel".into()),
                (Tipo::Caminho, "relatorios".into()),
                (Tipo::Parametro, "pagina".into()),
                (Tipo::Parametro, "ordem".into()),
            ]
        );
    }

    #[test]
    fn decodifica_acentos() {
        let t = extrair("http://exemplo.com.br/relat%C3%B3rios");
        assert_eq!(t, vec![(Tipo::Caminho, "relatórios".into())]);
    }

    #[test]
    fn url_invalida_nao_gera_termos() {
        assert_eq!(extrair("http://"), Vec::new());
    }
}
