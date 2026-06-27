#![allow(dead_code, unused_imports)]

use color_eyre::Result;
use ratatui::{layout::Rect, Frame};
use tokio::sync::mpsc::UnboundedSender;

use super::Component;
use crate::{action::Action, config::Config, tui::Event};

/// Inline search bar rendered at the top of the browser panel.
/// Emits `Action::SearchInput(query)` on each keystroke so the browser
/// can filter its list reactively.
pub struct SearchBar {
    action_tx: Option<UnboundedSender<Action>>,
    config: Config,
    input: String,
    visible: bool,
}

impl SearchBar {
    pub fn new() -> Self {
        Self {
            action_tx: None,
            config: Config::default(),
            input: String::new(),
            visible: false,
        }
    }
}

impl Component for SearchBar {
    fn register_action_handler(&mut self, tx: UnboundedSender<Action>) -> Result<()> {
        self.action_tx = Some(tx);
        Ok(())
    }

    fn register_config_handler(&mut self, config: Config) -> Result<()> {
        self.config = config;
        Ok(())
    }

    fn update(&mut self, action: &Action) -> Result<Option<Action>> {
        // TODO: handle ToggleSearch, SearchInput, SearchClear, SearchSubmit
        let _ = action;
        Ok(None)
    }

    fn draw(&mut self, _frame: &mut Frame, _area: Rect) -> Result<()> {
        // TODO: render a bordered input line when visible
        Ok(())
    }
}
