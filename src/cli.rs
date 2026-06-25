use std::{fmt::Display, path::PathBuf, str::FromStr};

use clap::{ArgAction, Parser};
use tracing_subscriber::filter::{self, Directive};

/// adeya — browse, preview, and download open-source licenses
#[derive(Debug, Parser)]
#[command(author, version, about)]
pub struct Cli {
    /// Logging verbosity level
    #[arg(short, long, default_value_t = LogLevel::Info)]
    pub log_level: LogLevel,

    /// Read the GitHub token from the environment variable GITHUB_TOKEN
    /// instead of the system keyring.
    #[arg(short = 'e', long, action = ArgAction::SetTrue)]
    pub env_token: bool,

    /// Store a new GitHub token in the system keyring and exit.
    #[arg(short = 's', long, value_name = "TOKEN")]
    pub set_token: Option<String>,

    #[arg(long)]
    pub config_file: Option<PathBuf>,
}

#[derive(clap::ValueEnum, Clone, Debug, Copy)]
pub enum LogLevel {
    Trace,
    Debug,
    Info,
    Warn,
    Error,
    None,
}

impl Display for LogLevel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let s = match self {
            LogLevel::Trace => "trace",
            LogLevel::Debug => "debug",
            LogLevel::Info => "info",
            LogLevel::Warn => "warn",
            LogLevel::Error => "error",
            LogLevel::None => "none",
        };
        write!(f, "{s}")
    }
}

impl TryFrom<LogLevel> for Directive {
    type Error = filter::ParseError;
    fn try_from(value: LogLevel) -> Result<Self, Self::Error> {
        Directive::from_str(&value.to_string())
    }
}
