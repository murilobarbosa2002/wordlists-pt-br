//! Checagens de qualidade das listas, usadas localmente e no CI.

use std::collections::HashSet;
use std::path::Path;

use anyhow::{Context, Result};

use crate::pii::is_personal_data_in_curated_list;

/// Verifica o conteúdo de um arquivo de lista e devolve os problemas encontrados.
#[must_use]
pub fn verificar_conteudo(bytes: &[u8]) -> Vec<String> {
    let Ok(texto) = std::str::from_utf8(bytes) else {
        return vec!["não é UTF-8 válido".into()];
    };
    let mut problemas = Vec::new();
    if texto.contains('\r') {
        problemas.push("contém CR (use quebra de linha LF)".into());
    }
    if !texto.is_empty() && !texto.ends_with('\n') {
        problemas.push("sem quebra de linha no final".into());
    }
    let mut vistos = HashSet::new();
    for (i, linha) in texto.lines().enumerate() {
        let n = i + 1;
        if linha.trim().is_empty() {
            problemas.push(format!("linha {n}: vazia"));
            continue;
        }
        if linha != linha.trim() {
            problemas.push(format!("linha {n}: espaços nas pontas"));
        }
        if !vistos.insert(linha) {
            problemas.push(format!("linha {n}: duplicada"));
        }
        if is_personal_data_in_curated_list(linha) {
            problemas.push(format!("linha {n}: parece conter dado pessoal"));
        }
    }
    problemas
}

/// Verifica todos os `.txt` dentro dos diretórios dados. Devolve `(arquivo, problema)`.
pub fn verificar_diretorios(raizes: &[&Path]) -> Result<Vec<(String, String)>> {
    let mut saida = Vec::new();
    for raiz in raizes {
        if !raiz.exists() {
            continue;
        }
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
                    for p in verificar_conteudo(&bytes) {
                        saida.push((caminho.display().to_string(), p));
                    }
                }
            }
        }
    }
    saida.sort();
    Ok(saida)
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn aceita_lista_boa_e_vazia() {
        assert_eq!(verificar_conteudo(b"painel\nadmin\n"), Vec::<String>::new());
        assert_eq!(verificar_conteudo(b""), Vec::<String>::new());
    }

    #[test]
    fn aponta_problemas() {
        let p = verificar_conteudo(b"a\n\na\n b\r\nc");
        let junto = p.join("|");
        assert!(junto.contains("vazia"));
        assert!(junto.contains("duplicada"));
        assert!(junto.contains("espaços"));
        assert!(junto.contains("CR"));
        assert!(junto.contains("sem quebra"));
    }

    #[test]
    fn aponta_dado_pessoal_e_encoding() {
        assert!(
            verificar_conteudo(b"529.982.247-25\n")
                .join("")
                .contains("dado pessoal")
        );
        assert!(verificar_conteudo(&[0xff, 0xfe]).join("").contains("UTF-8"));
    }
}
