#![allow(dead_code)]

use serde::{Deserialize, Serialize};

/// Application configuration.
/// Loaded once at startup and distributed to every component via
/// `Component::register_config_handler`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Config {
    /// GitHub personal access token. Read from `GITHUB_TOKEN` env var or keyring.
    pub github_token: Option<String>,
    /// Tick rate in milliseconds (default: 250).
    pub tick_rate: u64,
    /// Frame rate in milliseconds (default: 16 ≈ 60 fps).
    pub frame_rate: u64,
}

impl Config {
    /// Load config. Stub — returns a default instance.
    pub fn load() -> color_eyre::Result<Self> {
        todo!("read GITHUB_TOKEN env var or keyring; read optional config file")
    }
}
