use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::RwLock;

use crate::config::{AppConfig, PipelineConfig, build_pipeline};
use crate::pipeline::Pipeline;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HotReloadConfig {
    #[serde(default = "default_enabled")]
    pub enabled: bool,
    #[serde(default = "default_interval")]
    pub interval_ms: u64,
    #[serde(default)]
    pub config_path: Option<String>,
}

fn default_enabled() -> bool {
    true
}

fn default_interval() -> u64 {
    5000
}

impl Default for HotReloadConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            interval_ms: 5000,
            config_path: None,
        }
    }
}

pub struct PipelineHandle {
    pub name: String,
    pub config: PipelineConfig,
    pub pipeline: Arc<Pipeline>,
}

pub struct HotReloader {
    config_path: PathBuf,
    pipelines: Arc<RwLock<Vec<PipelineHandle>>>,
    interval: Duration,
    last_modified: Arc<RwLock<Option<std::time::SystemTime>>>,
}

impl HotReloader {
    pub fn new(config_path: impl AsRef<Path>) -> Self {
        Self {
            config_path: config_path.as_ref().to_path_buf(),
            pipelines: Arc::new(RwLock::new(Vec::new())),
            interval: Duration::from_millis(5000),
            last_modified: Arc::new(RwLock::new(None)),
        }
    }

    pub fn with_interval(mut self, interval_ms: u64) -> Self {
        self.interval = Duration::from_millis(interval_ms);
        self
    }

    pub fn pipelines(&self) -> Arc<RwLock<Vec<PipelineHandle>>> {
        self.pipelines.clone()
    }

    pub async fn load_initial(&self) -> anyhow::Result<()> {
        let config = AppConfig::from_file(self.config_path.to_str().unwrap())?;
        config.validate()?;
        self.apply_config(&config).await?;
        *self.last_modified.write().await = self.get_modified_time()?;
        Ok(())
    }

    fn get_modified_time(&self) -> anyhow::Result<Option<std::time::SystemTime>> {
        let metadata = std::fs::metadata(&self.config_path)?;
        Ok(Some(metadata.modified()?))
    }

    async fn apply_config(&self, config: &AppConfig) -> anyhow::Result<()> {
        let mut handles = Vec::new();
        for pipeline_config in &config.pipelines {
            let pipeline = build_pipeline(pipeline_config)?;
            handles.push(PipelineHandle {
                name: pipeline_config.name.clone(),
                config: pipeline_config.clone(),
                pipeline: Arc::new(pipeline),
            });
        }
        *self.pipelines.write().await = handles;
        Ok(())
    }

    pub async fn reload_if_changed(&self) -> anyhow::Result<bool> {
        let current = self.get_modified_time()?;
        let mut last = self.last_modified.write().await;

        if current != *last {
            let config = AppConfig::from_file(self.config_path.to_str().unwrap())?;
            config.validate()?;
            self.apply_config(&config).await?;
            *last = current;
            Ok(true)
        } else {
            Ok(false)
        }
    }

    pub async fn watch(self: Arc<Self>) -> anyhow::Result<()> {
        let self_clone = self.clone();
        tokio::spawn(async move {
            loop {
                match self_clone.reload_if_changed().await {
                    Ok(true) => {
                        eprintln!("[HotReloader] 配置已重新加载");
                    }
                    Ok(false) => {}
                    Err(e) => {
                        eprintln!("[HotReloader] 重载配置失败: {}", e);
                    }
                }
                tokio::time::sleep(self_clone.interval).await;
            }
        });
        Ok(())
    }
}
