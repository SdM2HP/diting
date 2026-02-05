use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use config::{Config as ConfigLoader, File};
use std::env;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub cpu_threshold: f32,
    pub mem_threshold: f32,
    pub disk_threshold: f32,
    pub interval: u64,
    pub log_dir: String,
    pub log_file: String,
}

impl Config {
    pub fn load() -> Result<Self> {
        let run_mode = env::var("RUN_MODE").unwrap_or_else(|_| "development".into());

        let loader = ConfigLoader::builder()
            // Set defaults
            .set_default("cpu_threshold", 80.0)?
            .set_default("mem_threshold", 75.0)?
            .set_default("disk_threshold", 85.0)?
            .set_default("interval", 10)?
            .set_default("log_dir", "logs")?
            .set_default("log_file", "server_alert.log")?
            // Add configuration file (if exists)
            // Supports config.json, config.toml, config.yaml, config.ini, etc.
            .add_source(File::with_name("config").required(false))
            // Add environment specific config (e.g. config.development.yaml)
            .add_source(File::with_name(&format!("config.{}", run_mode)).required(false))
            // Add environment variables (e.g. APP_CPU_THRESHOLD=90)
            .add_source(config::Environment::with_prefix("APP"))
            .build()
            .context("Failed to build configuration")?;

        loader.try_deserialize().context("Failed to deserialize configuration")
    }
}
