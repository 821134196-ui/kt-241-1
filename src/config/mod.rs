use serde::{Deserialize, Serialize};
use std::sync::Arc;

use crate::pipeline::{Pipeline, PipelineBuilder, Stage, Source, Sink};
use crate::parser::{ParserStage, ParserConfig};
use crate::transform::{
    FieldMapperStage, FieldMapperConfig,
    TimestampNormalizerStage, TimestampNormalizerConfig,
    FlattenStage, FlattenConfig,
    AddMetadataStage, AddMetadataConfig,
};
use crate::masker::{MaskerStage, MaskerConfig};
use crate::filter::{
    LevelFilterStage, LevelFilterConfig,
    FieldFilterStage, FieldFilterConfig,
    SamplerStage, SamplerConfig,
    DeduplicatorStage, DeduplicatorConfig,
};
use crate::output::{
    StdoutSink, StdoutSinkConfig,
    FileSink, FileSinkConfig,
    HttpSink, HttpSinkConfig,
    KafkaSink, KafkaSinkConfig,
    OutputConfig,
};
use crate::input::{StdinSource, FileSource, TailSource};

pub mod hot_reload;

pub use hot_reload::{HotReloader, HotReloadConfig};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InputConfig {
    #[serde(default)]
    pub kind: String,
    #[serde(default)]
    pub path: Option<String>,
}

impl Default for InputConfig {
    fn default() -> Self {
        Self {
            kind: "stdin".to_string(),
            path: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum StageConfig {
    Parser(ParserConfig),
    FieldMapper(FieldMapperConfig),
    TimestampNormalizer(TimestampNormalizerConfig),
    Flatten(FlattenConfig),
    AddMetadata(AddMetadataConfig),
    Masker(MaskerConfig),
    LevelFilter(LevelFilterConfig),
    FieldFilter(FieldFilterConfig),
    Sampler(SamplerConfig),
    Deduplicator(DeduplicatorConfig),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PipelineConfig {
    pub name: String,
    #[serde(default)]
    pub input: InputConfig,
    #[serde(default)]
    pub stages: Vec<StageConfig>,
    #[serde(default)]
    pub outputs: Vec<OutputConfig>,
    #[serde(default)]
    pub batch_size: Option<usize>,
}

impl Default for PipelineConfig {
    fn default() -> Self {
        Self {
            name: "default".to_string(),
            input: InputConfig::default(),
            stages: Vec::new(),
            outputs: Vec::new(),
            batch_size: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    #[serde(default)]
    pub pipelines: Vec<PipelineConfig>,
    #[serde(default)]
    pub hot_reload: Option<HotReloadConfig>,
}

impl AppConfig {
    pub fn from_file(path: &str) -> anyhow::Result<Self> {
        let content = std::fs::read_to_string(path)?;
        let config: AppConfig = serde_yaml::from_str(&content)?;
        Ok(config)
    }

    pub fn from_str(yaml: &str) -> anyhow::Result<Self> {
        let config: AppConfig = serde_yaml::from_str(yaml)?;
        Ok(config)
    }

    pub fn validate(&self) -> anyhow::Result<()> {
        if self.pipelines.is_empty() {
            return Err(anyhow::anyhow!("至少需要配置一个 pipeline"));
        }
        for (i, pipeline) in self.pipelines.iter().enumerate() {
            if pipeline.name.is_empty() {
                return Err(anyhow::anyhow!("第 {} 个 pipeline 缺少 name", i + 1));
            }
            if pipeline.outputs.is_empty() {
                return Err(anyhow::anyhow!(
                    "pipeline '{}' 至少需要一个 output",
                    pipeline.name
                ));
            }
        }
        Ok(())
    }
}

pub fn build_source(config: &InputConfig) -> anyhow::Result<Arc<dyn Source>> {
    match config.kind.to_lowercase().as_str() {
        "stdin" => Ok(Arc::new(StdinSource::new())),
        "file" => {
            let path = config
                .path
                .as_deref()
                .ok_or_else(|| anyhow::anyhow!("file input 需要 path 参数"))?;
            Ok(Arc::new(FileSource::new(path)))
        }
        "tail" => {
            let path = config
                .path
                .as_deref()
                .ok_or_else(|| anyhow::anyhow!("tail input 需要 path 参数"))?;
            Ok(Arc::new(TailSource::new(path)))
        }
        other => Err(anyhow::anyhow!("未知的 input 类型: {}", other)),
    }
}

pub fn build_stage(config: &StageConfig) -> anyhow::Result<Arc<dyn Stage>> {
    match config {
        StageConfig::Parser(cfg) => Ok(Arc::new(ParserStage::new(cfg.clone())?)),
        StageConfig::FieldMapper(cfg) => Ok(Arc::new(FieldMapperStage::new(cfg.clone()))),
        StageConfig::TimestampNormalizer(cfg) => {
            Ok(Arc::new(TimestampNormalizerStage::new(cfg.clone())))
        }
        StageConfig::Flatten(cfg) => Ok(Arc::new(FlattenStage::new(cfg.clone()))),
        StageConfig::AddMetadata(cfg) => Ok(Arc::new(AddMetadataStage::new(cfg.clone()))),
        StageConfig::Masker(cfg) => Ok(Arc::new(MaskerStage::new(cfg.clone())?)),
        StageConfig::LevelFilter(cfg) => Ok(Arc::new(LevelFilterStage::new(cfg.clone()))),
        StageConfig::FieldFilter(cfg) => Ok(Arc::new(FieldFilterStage::new(cfg.clone())?)),
        StageConfig::Sampler(cfg) => Ok(Arc::new(SamplerStage::new(cfg.clone()))),
        StageConfig::Deduplicator(cfg) => Ok(Arc::new(DeduplicatorStage::new(cfg.clone()))),
    }
}

pub fn build_sink(config: &OutputConfig) -> anyhow::Result<Arc<dyn Sink>> {
    match config {
        OutputConfig::Stdout(cfg) => Ok(Arc::new(StdoutSink::new(cfg.clone()))),
        OutputConfig::File(cfg) => Ok(Arc::new(FileSink::new(cfg.clone()))),
        OutputConfig::Http(cfg) => Ok(Arc::new(HttpSink::new(cfg.clone()))),
        OutputConfig::Kafka(cfg) => Ok(Arc::new(KafkaSink::new(cfg.clone()))),
    }
}

pub fn build_pipeline(config: &PipelineConfig) -> anyhow::Result<Pipeline> {
    let mut builder = PipelineBuilder::new();

    if let Some(bs) = config.batch_size {
        builder = builder.batch_size(bs);
    }

    let source = build_source(&config.input)?;
    builder = builder.source(source);

    for stage_config in &config.stages {
        let stage = build_stage(stage_config)?;
        builder = builder.stage(stage);
    }

    for output_config in &config.outputs {
        let sink = build_sink(output_config)?;
        builder = builder.sink(sink);
    }

    Ok(builder.build())
}
