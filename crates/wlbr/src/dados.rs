//! Formato intermediário em TSV: `dominio<TAB>tipo<TAB>termo`. Nunca contém URL completa.

use anyhow::{Result, bail};

use crate::url_termos::Tipo;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Registro {
    pub dominio: String,
    pub tipo: Tipo,
    pub termo: String,
}

impl Registro {
    #[must_use]
    pub fn para_linha(&self) -> String {
        format!("{}\t{}\t{}", self.dominio, self.tipo.como_str(), self.termo)
    }

    pub fn de_linha(linha: &str) -> Result<Self> {
        let mut partes = linha.splitn(3, '\t');
        let (Some(dominio), Some(tipo), Some(termo)) =
            (partes.next(), partes.next(), partes.next())
        else {
            bail!("linha fora do formato dominio<TAB>tipo<TAB>termo");
        };
        let Some(tipo) = Tipo::de_str(tipo) else {
            bail!("tipo desconhecido: {tipo}")
        };
        Ok(Self {
            dominio: dominio.to_owned(),
            tipo,
            termo: termo.to_owned(),
        })
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn ida_e_volta() {
        let r = Registro {
            dominio: "exemplo.gov.br".into(),
            tipo: Tipo::Caminho,
            termo: "painel".into(),
        };
        assert_eq!(Registro::de_linha(&r.para_linha()).unwrap(), r);
    }

    #[test]
    fn linha_invalida_e_erro() {
        assert!(Registro::de_linha("so-uma-coluna").is_err());
        assert!(Registro::de_linha("a\tinvalido\tb").is_err());
    }
}
