//! Comparação das listas com o `SecLists`.

use std::collections::HashSet;
use std::path::Path;

use anyhow::{Context, Result};

/// Lê todos os `.txt` abaixo de `raiz` e junta os termos, em minúsculas, num conjunto.
pub fn termos_do_diretorio(raiz: &Path) -> Result<HashSet<String>> {
    let mut termos = HashSet::new();
    let mut pilha = vec![raiz.to_path_buf()];
    while let Some(dir) = pilha.pop() {
        for entrada in
            std::fs::read_dir(&dir).with_context(|| format!("lendo {}", dir.display()))?
        {
            let caminho = entrada?.path();
            if caminho.is_dir() {
                pilha.push(caminho);
            } else if caminho.extension().is_some_and(|e| e == "txt") {
                let bytes = std::fs::read(&caminho)?;
                for l in String::from_utf8_lossy(&bytes).lines() {
                    let t = l.trim().trim_start_matches('/').to_lowercase();
                    if !t.is_empty() && !t.starts_with('#') {
                        termos.insert(t);
                    }
                }
            }
        }
    }
    Ok(termos)
}

#[derive(Debug, PartialEq, Eq)]
pub struct Comparacao {
    pub total: usize,
    pub ja_cobertos: usize,
    pub novos: Vec<String>,
}

impl Comparacao {
    /// Porcentagem de termos que o `SecLists` já tem.
    #[must_use]
    #[allow(clippy::cast_precision_loss)] // contagens de listas cabem com folga em f64
    pub fn sobreposicao(&self) -> f64 {
        if self.total == 0 {
            0.0
        } else {
            self.ja_cobertos as f64 * 100.0 / self.total as f64
        }
    }
}

#[must_use]
#[allow(clippy::implicit_hasher)] // API interna: o conjunto sempre usa o hasher padrão
pub fn comparar(lista: &[String], seclists: &HashSet<String>) -> Comparacao {
    let mut novos = Vec::new();
    let mut ja = 0;
    for t in lista {
        if seclists.contains(&t.trim_start_matches('/').to_lowercase()) {
            ja += 1;
        } else {
            novos.push(t.clone());
        }
    }
    Comparacao {
        total: lista.len(),
        ja_cobertos: ja,
        novos,
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn calcula_sobreposicao_e_novos() {
        let sec: HashSet<String> = ["admin", "login"].iter().map(|s| (*s).to_owned()).collect();
        let c = comparar(
            &[
                "admin".into(),
                "painel".into(),
                "/Login".into(),
                "boleto".into(),
            ],
            &sec,
        );
        assert_eq!(c.ja_cobertos, 2);
        assert_eq!(c.novos, ["painel", "boleto"]);
        assert!((c.sobreposicao() - 50.0).abs() < f64::EPSILON);
    }

    #[test]
    fn lista_vazia_nao_divide_por_zero() {
        assert!(comparar(&[], &HashSet::new()).sobreposicao().abs() < f64::EPSILON);
    }
}
