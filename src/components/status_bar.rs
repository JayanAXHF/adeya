#![allow(dead_code, unused_imports)]

use color_eyre::Result;
use ratatui::{layout::Rect, Frame};
use tokio::sync::mpsc::UnboundedSender;

use super::Component;
use crate::{action::Action, config::Config};

/// Single-row bar at the bottom of the screen.
/// Shows: current focus indicator, brief hint line, loading state.
pub struct StatusBar {
    action_tx: Option<UnboundedSender<Action>>,
    config: Config,
    loading: bool,
    message: Option<String>,
}

impl StatusBar {
    pub fn new() -> Self {
        Self {
            action_tx: None,
            config: Config::default(),
            loading: false,
            message: None,
        }
    }
}

impl Component for StatusBar {
    fn register_action_handler(&mut self, tx: UnboundedSender<Action>) -> Result<()> {
        self.action_tx = Some(tx);
        Ok(())
    }

    fn register_config_handler(&mut self, config: Config) -> Result<()> {
        self.config = config;
        Ok(())
    }

    fn update(&mut self, action: &Action) -> Result<Option<Action>> {
        // TODO: handle FetchLicenses -> set loading=true, LicensesLoaded -> loading=false
        // TODO: handle Error -> display message
        let _ = action;
        Ok(None)
    }

    fn draw(&mut self, _frame: &mut Frame, _area: Rect) -> Result<()> {
        // TODO: render one-line Paragraph with hint text + spinner when loading
        Ok(())
    }
}
