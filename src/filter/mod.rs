use serde::{Deserialize, Serialize};

pub mod level_filter;
pub mod field_filter;
pub mod sampler;
pub mod deduplicator;

pub use level_filter::{LevelFilterStage, LevelFilterConfig};
pub use field_filter::{FieldFilterStage, FieldFilterConfig, FieldCondition, FilterOperator};
pub use sampler::{SamplerStage, SamplerConfig};
pub use deduplicator::{DeduplicatorStage, DeduplicatorConfig};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum FilterConfig {
    Level(LevelFilterConfig),
    Field(FieldFilterConfig),
    Sample(SamplerConfig),
    Deduplicate(DeduplicatorConfig),
}
