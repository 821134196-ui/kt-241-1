use serde::{Deserialize, Serialize};

pub mod field_mapper;
pub mod timestamp_normalizer;
pub mod flatten;
pub mod add_metadata;

pub use field_mapper::{FieldMapperStage, FieldMapperConfig};
pub use timestamp_normalizer::{TimestampNormalizerStage, TimestampNormalizerConfig};
pub use flatten::{FlattenStage, FlattenConfig};
pub use add_metadata::{AddMetadataStage, AddMetadataConfig};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum TransformConfig {
    FieldMapper(FieldMapperConfig),
    TimestampNormalizer(TimestampNormalizerConfig),
    Flatten(FlattenConfig),
    AddMetadata(AddMetadataConfig),
}
