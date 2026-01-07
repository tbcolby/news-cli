use anyhow::Result;
use serde::Deserialize;
use std::fs;

#[derive(Debug, Clone, Deserialize)]
pub struct Source {
    pub name: String,
    pub url: String,
    pub bias: String,
    #[serde(rename = "type")]
    pub source_type: String,
    pub country: String,
    pub note: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct SourcesConfig {
    pub sources: Vec<Source>,
}

impl SourcesConfig {
    pub fn load(path: &str) -> Result<Self> {
        let content = fs::read_to_string(path)?;
        let config: SourcesConfig = toml::from_str(&content)?;
        Ok(config)
    }

    pub fn get_by_bias(&self, bias: &str) -> Vec<&Source> {
        self.sources
            .iter()
            .filter(|s| s.bias == bias)
            .collect()
    }

    pub fn get_by_type(&self, source_type: &str) -> Vec<&Source> {
        self.sources
            .iter()
            .filter(|s| s.source_type == source_type)
            .collect()
    }
}
