use anyhow::{Result, bail};

use crate::url_terms::TermKind;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Record {
    pub domain: String,
    pub kind: TermKind,
    pub term: String,
}

impl Record {
    #[must_use]
    pub fn to_line(&self) -> String {
        format!("{}\t{}\t{}", self.domain, self.kind.name(), self.term)
    }

    pub fn from_line(line: &str) -> Result<Self> {
        let mut parts = line.splitn(3, '\t');
        let (Some(domain), Some(kind), Some(term)) = (parts.next(), parts.next(), parts.next())
        else {
            bail!("linha fora do formato domínio<TAB>tipo<TAB>termo");
        };
        let Some(kind) = TermKind::from_name(kind) else {
            bail!("tipo desconhecido: {kind}")
        };
        Ok(Self {
            domain: domain.to_owned(),
            kind,
            term: term.to_owned(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_reads_back_as_the_same_record() {
        let record = Record {
            domain: "exemplo.gov.br".into(),
            kind: TermKind::Path,
            term: "painel".into(),
        };
        assert_eq!(Record::from_line(&record.to_line()).unwrap(), record);
    }

    #[test]
    fn invalid_line_is_an_error() {
        assert!(Record::from_line("so-uma-coluna").is_err());
        assert!(Record::from_line("a\tinvalido\tb").is_err());
    }
}
