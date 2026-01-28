use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub seed: Option<u64>,
    pub haystack: HaystackConfig,
    pub needles: NeedleConfig,
    pub test: TestConfig,
    pub output: OutputConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HaystackConfig {
    pub source: String,
    #[serde(default)]
    pub corpus: Option<CorpusConfig>,
    #[serde(default)]
    pub code: Option<CodeConfig>,
    #[serde(default)]
    pub mix: Option<MixConfig>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CorpusConfig {
    pub paths: Vec<PathBuf>,
    pub file_types: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CodeConfig {
    pub languages: Vec<String>,
    pub style: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MixConfig {
    pub narrative: f64,
    pub technical: f64,
    pub code: f64,
    pub structured: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NeedleConfig {
    pub complexity: String,
    pub retrieval_question: String,
    #[serde(default)]
    pub template: Option<NeedleTemplate>,
    #[serde(default)]
    pub simple: Option<SimpleNeedleConfig>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NeedleTemplate {
    pub r#type: String,
    pub chain_length: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SimpleNeedleConfig {
    pub template: String,
    pub value_type: String,
    pub value_length: Option<usize>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TestConfig {
    pub r#type: String,
    pub tokenizer: String,
    #[serde(default)]
    pub positions: PositionConfig,
    #[serde(default)]
    pub context_lengths: ContextLengthConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PositionConfig {
    #[serde(default)]
    pub preset: Option<String>,
    #[serde(default)]
    pub method: Option<String>,
    #[serde(default)]
    pub min: f64,
    #[serde(default)]
    pub max: f64,
    #[serde(default)]
    pub count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ContextLengthConfig {
    pub base_length: usize,
    #[serde(default)]
    pub multipliers: Vec<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OutputConfig {
    pub directory: String,
    pub formats: Vec<String>,
    #[serde(default)]
    pub include_metadata: bool,
}

use anyhow::Result;
use std::fs;

pub fn load(path: &std::path::Path) -> Result<Config> {
    let content = fs::read_to_string(path)?;
    let config: Config = toml::from_str(&content)?;
    Ok(config)
}

pub fn validate(config: &Config) -> Result<()> {
    // Basic validation
    if config.test.context_lengths.base_length == 0 {
        return Err(anyhow::anyhow!(
            "Base context length must be greater than 0"
        ));
    }

    if config.test.positions.count == 0 {
        return Err(anyhow::anyhow!("Position count must be greater than 0"));
    }

    Ok(())
}
