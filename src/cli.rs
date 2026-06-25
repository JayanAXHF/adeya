use clap::{ArgAction, Parser};

/// adeya — browse, preview, and download open-source licenses
#[derive(Debug, Parser)]
#[command(author, version, about)]
pub struct Cli {
    /// Logging verbosity level
    #[arg(short, long, default_value = "info")]
    pub log_level: String,

    /// Read the GitHub token from the environment variable GITHUB_TOKEN
    /// instead of the system keyring.
    #[arg(short = 'e', long, action = ArgAction::SetTrue)]
    pub env_token: bool,

    /// Store a new GitHub token in the system keyring and exit.
    #[arg(short = 's', long, value_name = "TOKEN")]
    pub set_token: Option<String>,
}
