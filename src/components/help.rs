#![allow(dead_code, unused_imports)]

use color_eyre::Result;
use ratatui::{layout::Rect, Frame};
use tokio::sync::mpsc::UnboundedSender;

use super::Component;
use crate::{action::Action, config::Config};

/// Modal overlay listing all keybindings.
/// Toggled by `Action::ToggleHelp`.
pub struct Help {
    action_tx: Option<UnboundedSender<Action>>,
    config: Config,
    visible: bool,
}

impl Help {
    pub fn new() -> Self {
        Self {
            action_tx: None,
            config: Config::default(),
            visible: false,
        }
    }
}

impl Component for Help {
    fn register_action_handler(&mut self, tx: UnboundedSender<Action>) -> Result<()> {
        self.action_tx = Some(tx);
        Ok(())
    }

    fn register_config_handler(&mut self, config: Config) -> Result<()> {
        self.config = config;
        Ok(())
    }

    fn update(&mut self, action: &Action) -> Result<Option<Action>> {
        // TODO: handle ToggleHelp
        let _ = action;
        Ok(None)
    }

    fn draw(&mut self, _frame: &mut Frame, _area: Rect) -> Result<()> {
        // TODO: render centered popup Table of key → description pairs
        Ok(())
    }
}
