use clap::Parser;
use color_eyre::Result;

mod action;
mod api;
mod app;
mod cli;
mod components;
mod config;
mod error;
mod tui;

use cli::Cli;
use config::Config;

#[tokio::main]
async fn main() -> Result<()> {
    color_eyre::install()?;

    let args = Cli::parse();

    // Initialise structured logging to a file (not stderr — ratatui owns stderr).
    // TODO: set up tracing-subscriber with env-filter and a rolling file appender.
    let _ = &args.log_level;

    // Handle --set-token early exit.
    if let Some(_token) = &args.set_token {
        // TODO: store token in keyring and exit
        todo!("store token and exit");
    }

    let config = Config::load()?;
    let mut app = app::App::new(config)?;
    app.run().await?;

    Ok(())
}
