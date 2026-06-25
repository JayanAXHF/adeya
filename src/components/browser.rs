#![allow(dead_code, unused_imports)]

use color_eyre::Result;
use ratatui::{layout::Rect, Frame};
use tokio::sync::mpsc::UnboundedSender;

use super::Component;
use crate::{action::Action, api::types::License, config::Config, tui::Event};

/// Scrollable list of all available licenses fetched from the GitHub GraphQL API.
/// Responsible for: rendering the list, handling list navigation keys,
/// and emitting `Action::FetchLicense(key)` when a license is selected.
pub struct Browser {
    action_tx: Option<UnboundedSender<Action>>,
    config: Config,
    /// Cached full list (populated after `Action::LicensesLoaded`).
    licenses: Vec<License>,
    /// Index of the highlighted row.
    selected: usize,
    /// Whether this panel currently holds keyboard focus.
    focused: bool,
}

impl Browser {
    pub fn new() -> Self {
        Self {
            action_tx: None,
            config: Config::default(),
            licenses: Vec::new(),
            selected: 0,
            focused: true,
        }
    }
}

impl Component for Browser {
    fn register_action_handler(&mut self, tx: UnboundedSender<Action>) -> Result<()> {
        self.action_tx = Some(tx);
        Ok(())
    }

    fn register_config_handler(&mut self, config: Config) -> Result<()> {
        self.config = config;
        Ok(())
    }

    fn handle_events(&mut self, event: Option<Event>) -> Result<Option<Action>> {
        // TODO: navigate list, trigger selection
        let _ = event;
        Ok(None)
    }

    fn update(&mut self, action: Action) -> Result<Option<Action>> {
        // TODO: handle LicensesLoaded, SelectNext/Prev, Confirm
        let _ = action;
        Ok(None)
    }

    fn draw(&mut self, _frame: &mut Frame, _area: Rect) -> Result<()> {
        // TODO: render ratatui List widget
        Ok(())
    }
}
