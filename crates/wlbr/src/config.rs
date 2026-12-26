use std::fmt;
use std::path::Path;

use anyhow::{Context, Result, bail};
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

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(try_from = "String")]
pub struct SectorName(String);

impl SectorName {
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for SectorName {
    type Error = anyhow::Error;

    fn try_from(name: String) -> Result<Self> {
        let has_only_allowed_characters = name
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || character == '-');
        if name.is_empty() || !has_only_allowed_characters {
            bail!("nome de setor inválido: use só letras sem acento, números e hífen");
        }
        Ok(Self(name))
    }
}

impl fmt::Display for SectorName {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct Sector {
    pub name: SectorName,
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

#[cfg(test)]
mod tests {
    use super::*;

    fn parse_name(name: &str) -> Result<SectorName> {
        SectorName::try_from(name.to_owned())
    }

    #[test]
    fn accepts_letters_digits_and_hyphens() {
        for name in ["government", "ecommerce", "health-2", "SaaS"] {
            assert_eq!(parse_name(name).unwrap().as_str(), name);
        }
    }

    #[test]
    fn refuses_a_name_that_could_change_the_path() {
        for name in [
            "",
            ".",
            "..",
            "../outside",
            "a/b",
            "a\\b",
            "/absolute",
            "C:drive",
            "name.tsv",
            "saúde",
            "two words",
            "line\nbreak",
            "null\0byte",
        ] {
            assert!(parse_name(name).is_err(), "{name:?}");
        }
    }

    #[test]
    fn domain_sample_with_an_invalid_name_is_not_read() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("domains.toml");
        std::fs::write(&path, "[[sector]]\nname = \"a/b\"\nquota = 1\n").unwrap();
        let error = format!("{:#}", read_domain_sample(&path).unwrap_err());
        assert!(error.contains("domains.toml"), "{error}");
        assert!(error.contains("nome de setor inválido"), "{error}");
    }

    proptest::proptest! {
        #[test]
        fn every_accepted_name_stays_in_its_folder(name in r"[a-z0-9./\\:-]{1,4}") {
            if let Ok(name) = parse_name(&name) {
                let folder = Path::new("raw");
                let file = folder.join(format!("{name}.tsv"));
                proptest::prop_assert_eq!(file.parent(), Some(folder));
                proptest::prop_assert_eq!(file.components().count(), 2);
            }
        }
    }
}
