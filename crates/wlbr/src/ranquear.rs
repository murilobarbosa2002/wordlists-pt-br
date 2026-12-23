//! Contagem de frequência dos termos.

use std::collections::{BTreeMap, BTreeSet};

use crate::config::Regras;
use crate::dados::Registro;
use crate::url_termos::Tipo;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Linha {
    pub tipo: Tipo,
    pub termo: String,
    pub ocorrencias: usize,
    pub dominios: usize,
}

/// Agrega os registros, aplica `min_dominios` e `min_ocorrencias` e ordena do mais para o menos
/// frequente (domínios, depois ocorrências, depois ordem alfabética, para a saída ser estável).
#[must_use]
pub fn ranquear(registros: &[Registro], regras: &Regras) -> Vec<Linha> {
    let mut mapa: BTreeMap<(Tipo, &str), (usize, BTreeSet<&str>)> = BTreeMap::new();
    for r in registros {
        let e = mapa.entry((r.tipo, r.termo.as_str())).or_default();
        e.0 += 1;
        e.1.insert(r.dominio.as_str());
    }
    let mut linhas: Vec<Linha> = mapa
        .into_iter()
        .filter(|(_, (n, d))| *n >= regras.min_ocorrencias && d.len() >= regras.min_dominios)
        .map(|((tipo, termo), (ocorrencias, d))| Linha {
            tipo,
            termo: termo.to_owned(),
            ocorrencias,
            dominios: d.len(),
        })
        .collect();
    linhas.sort_by(|a, b| {
        b.dominios
            .cmp(&a.dominios)
            .then(b.ocorrencias.cmp(&a.ocorrencias))
            .then(a.tipo.cmp(&b.tipo))
            .then(a.termo.cmp(&b.termo))
    });
    linhas
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::config::regras_de_teste;

    fn reg(d: &str, t: &str) -> Registro {
        Registro {
            dominio: d.into(),
            tipo: Tipo::Caminho,
            termo: t.into(),
        }
    }

    #[test]
    fn aplica_cortes_e_ordena() {
        let mut v = Vec::new();
        for d in ["a.br", "b.br", "c.br"] {
            for _ in 0..2 {
                v.push(reg(d, "painel"));
            }
        }
        for d in ["a.br", "b.br", "c.br", "d.br"] {
            for _ in 0..2 {
                v.push(reg(d, "admin"));
            }
        }
        v.push(reg("a.br", "raro"));
        let r = ranquear(&v, &regras_de_teste());
        let termos: Vec<_> = r.iter().map(|l| l.termo.as_str()).collect();
        assert_eq!(termos, ["admin", "painel"]);
        assert_eq!(r[0].dominios, 4);
    }

    #[test]
    fn termo_em_um_dominio_so_nao_entra() {
        let v: Vec<_> = (0..10).map(|_| reg("a.br", "intranet-interna")).collect();
        assert_eq!(ranquear(&v, &regras_de_teste()), Vec::new());
    }
}
