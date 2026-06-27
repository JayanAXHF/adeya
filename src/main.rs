use clap::Parser;
use color_eyre::Result;

mod action;
mod api;
mod app;
mod auth;
mod cli;
mod components;
mod config;
mod error;
mod logging;
mod macros;
mod tui;

use cli::Cli;
use config::Config;

use crate::{auth::AuthProvider, config::ConfigLoadOpt, logging::LoggingConfig};

pub const APP_NAME: &str = env!("CARGO_PKG_NAME");

#[tokio::main]
async fn main() -> Result<()> {
    color_eyre::install()?;

    let args = Cli::parse();

    let log_level = args.log_level;
    let logging_config = LoggingConfig::new(log_level);
    logging::init(logging_config)?;

    // Handle --set-token early exit.
    if let Some(token) = &args.set_token {
        let auth = crate::auth::keyring::KeyringAuth::new(APP_NAME)?;

        auth.set_token(token)?;
        return Ok(());
    }

    let cfg_load_opt = ConfigLoadOpt::new(&args)?;
    let config = Config::load(cfg_load_opt)?;
    let mut app = app::App::new(config)?;
    app.run().await?;

    Ok(())
}
