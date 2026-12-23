//! Leitura de `config/coleta.toml`, `config/dominios.toml` e `config/stoplist.txt`.

use std::path::Path;

use anyhow::{Context, Result};
use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
pub struct Regras {
    pub min_dominios: usize,
    pub min_ocorrencias: usize,
    pub min_tamanho: usize,
    pub max_tamanho: usize,
    pub max_digitos: usize,
    pub max_palavras_slug: usize,
    #[serde(default)]
    pub ignorar: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ParamsColeta {
    pub pausa_ms: u64,
    pub max_paginas: u32,
    pub max_tentativas: u32,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Coleta {
    pub regras: Regras,
    pub coleta: ParamsColeta,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Setor {
    pub nome: String,
    pub cota: usize,
    #[serde(default)]
    pub dominios: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Dominios {
    #[serde(rename = "setor", default)]
    pub setores: Vec<Setor>,
}

/// Lista de termos descartados e de sufixos (extensões) descartados.
#[derive(Debug, Clone, Default)]
pub struct Stoplist {
    pub termos: Vec<String>,
    pub sufixos: Vec<String>,
}

impl Stoplist {
    #[must_use]
    pub fn de_texto(texto: &str) -> Self {
        let mut s = Stoplist::default();
        for linha in texto
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty() && !l.starts_with('#'))
        {
            if linha.starts_with('.') {
                s.sufixos.push(linha.to_owned());
            } else {
                s.termos.push(linha.to_owned());
            }
        }
        s
    }
}

pub fn ler_coleta(caminho: &Path) -> Result<Coleta> {
    let texto =
        std::fs::read_to_string(caminho).with_context(|| format!("lendo {}", caminho.display()))?;
    toml::from_str(&texto).with_context(|| format!("interpretando {}", caminho.display()))
}

pub fn ler_dominios(caminho: &Path) -> Result<Dominios> {
    let texto =
        std::fs::read_to_string(caminho).with_context(|| format!("lendo {}", caminho.display()))?;
    toml::from_str(&texto).with_context(|| format!("interpretando {}", caminho.display()))
}

pub fn ler_stoplist(caminho: &Path) -> Result<Stoplist> {
    let texto =
        std::fs::read_to_string(caminho).with_context(|| format!("lendo {}", caminho.display()))?;
    Ok(Stoplist::de_texto(&texto))
}

#[cfg(test)]
pub(crate) fn regras_de_teste() -> Regras {
    Regras {
        min_dominios: 3,
        min_ocorrencias: 5,
        min_tamanho: 2,
        max_tamanho: 30,
        max_digitos: 2,
        max_palavras_slug: 4,
        ignorar: vec!["wp-content".into()],
    }
}
