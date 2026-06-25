#![allow(dead_code)]

use std::{env, fs::File, io::Read, path::PathBuf, sync::LazyLock};

use serde::{Deserialize, Serialize};

use crate::{
    auth::AuthProvider,
    logging::{project_directory, PROJECT_NAME},
};

/// Application configuration.
/// Loaded once at startup and distributed to every component via
/// `Component::register_config_handler`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// GitHub personal access token. Read from `GITHUB_TOKEN` env var or keyring.
    pub github_token: Option<String>,
    /// Tick rate in milliseconds (default: 250).
    pub tick_rate: u64,
    /// Frame rate in milliseconds (default: 16 ≈ 60 fps).
    pub frame_rate: u64,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            github_token: None,
            tick_rate: 250,
            frame_rate: 16,
        }
    }
}

impl Config {
    /// Load config. Stub — returns a default instance.
    pub fn load(
        ConfigLoadOpt {
            token_source,
            cfg_file,
        }: ConfigLoadOpt,
    ) -> color_eyre::Result<Self> {
        let token = token_source.get_token()?;
        let mut cfg_raw = String::new();
        File::open(cfg_file.unwrap_or_else(get_config_dir))?.read_to_string(&mut cfg_raw)?;
        let mut cfg: Config = toml::from_str(&cfg_raw)?;
        cfg.github_token = Some(token);
        Ok(cfg)
    }
}

pub struct ConfigLoadOpt<'a> {
    token_source: &'a dyn AuthProvider,
    cfg_file: Option<PathBuf>,
}

pub static CONFIG_FOLDER: LazyLock<Option<PathBuf>> = LazyLock::new(|| {
    env::var(format!("{}_CONFIG", &*PROJECT_NAME))
        .ok()
        .map(PathBuf::from)
});

pub(crate) fn get_config_dir() -> PathBuf {
    if let Some(s) = CONFIG_FOLDER.clone() {
        s
    } else if let Some(proj_dirs) = project_directory() {
        proj_dirs.config_local_dir().to_path_buf()
    } else {
        PathBuf::from(".").join(".config")
    }
}
