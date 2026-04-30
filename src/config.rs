use std::{fs, path::PathBuf};

use anyhow::{Context, Result, anyhow};
use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize, Serialize)]
pub struct Config {
    pub relay_urls: Vec<String>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            relay_urls: Vec::new(),
        }
    }
}

impl Config {
    pub fn load(path: Option<PathBuf>) -> Result<Self> {
        if let Some(path) = &path {
            let content = fs::read_to_string(path)
                .with_context(|| format!("failed to read config: {}", path.display()))?;
            let config = toml::from_str(&content).context("invalid config")?;
            return Ok(config);
        }

        let mut config_dir =
            dirs::config_local_dir().ok_or(anyhow!("no system config directory"))?;
        config_dir.push("yomimasu");

        let mut path = config_dir.clone();
        path.push("config.toml");

        if fs::exists(&path)? {
            let content = fs::read_to_string(&path)
                .with_context(|| format!("failed to read config: {}", path.display()))?;
            let config = toml::from_str(&content).context("invalid config")?;
            Ok(config)
        } else {
            let config = Config::default();
            let content = toml::to_string_pretty(&config)?;
            fs::create_dir(config_dir).context("failed to create config directory")?;
            fs::write(&path, content).context("failed to write default config")?;
            Ok(config)
        }
    }
}
