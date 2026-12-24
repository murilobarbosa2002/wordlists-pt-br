use std::path::Path;

use anyhow::{Context, Result};
use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
pub struct Rules {
    pub min_domains: usize,
    pub min_occurrences: usize,
    pub min_length: usize,
    pub max_length: usize,
    pub max_digits: usize,
    pub max_slug_words: usize,
    #[serde(default)]
    pub ignored: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct RequestLimits {
    pub pause_ms: u64,
    pub max_pages: u32,
    pub max_attempts: u32,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CollectionConfig {
    pub rules: Rules,
    pub requests: RequestLimits,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Sector {
    pub name: String,
    pub quota: usize,
    #[serde(default)]
    pub domains: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct DomainSample {
    #[serde(rename = "sector", default)]
    pub sectors: Vec<Sector>,
}

#[derive(Debug, Clone, Default)]
pub struct Stoplist {
    pub terms: Vec<String>,
    pub suffixes: Vec<String>,
}

impl Stoplist {
    #[must_use]
    pub fn from_text(text: &str) -> Self {
        let mut stoplist = Stoplist::default();
        for line in text
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty() && !line.starts_with('#'))
        {
            if line.starts_with('.') {
                stoplist.suffixes.push(line.to_owned());
            } else {
                stoplist.terms.push(line.to_owned());
            }
        }
        stoplist
    }
}

pub fn read_collection_config(path: &Path) -> Result<CollectionConfig> {
    let text =
        std::fs::read_to_string(path).with_context(|| format!("lendo {}", path.display()))?;
    toml::from_str(&text).with_context(|| format!("interpretando {}", path.display()))
}

pub fn read_domain_sample(path: &Path) -> Result<DomainSample> {
    let text =
        std::fs::read_to_string(path).with_context(|| format!("lendo {}", path.display()))?;
    toml::from_str(&text).with_context(|| format!("interpretando {}", path.display()))
}

pub fn read_stoplist(path: &Path) -> Result<Stoplist> {
    let text =
        std::fs::read_to_string(path).with_context(|| format!("lendo {}", path.display()))?;
    Ok(Stoplist::from_text(&text))
}

#[cfg(test)]
pub(crate) fn rules_for_tests() -> Rules {
    Rules {
        min_domains: 3,
        min_occurrences: 5,
        min_length: 2,
        max_length: 30,
        max_digits: 2,
        max_slug_words: 4,
        ignored: vec!["wp-content".into()],
    }
}
