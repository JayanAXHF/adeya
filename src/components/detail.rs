#![allow(dead_code, unused_imports)]

use color_eyre::Result;
use ratatui::{layout::Rect, Frame};
use tokio::sync::mpsc::UnboundedSender;

use super::Component;
use crate::{action::Action, api::types::License, config::Config, tui::Event};

/// Scrollable pane that renders the full body text of the currently selected license,
/// plus its metadata (SPDX ID, permissions, conditions, limitations).
pub struct Detail {
    action_tx: Option<UnboundedSender<Action>>,
    config: Config,
    /// The license currently being displayed.
    current_license: Option<License>,
    scroll_offset: u16,
    focused: bool,
}

impl Detail {
    pub fn new() -> Self {
        Self {
            action_tx: None,
            config: Config::default(),
            current_license: None,
            scroll_offset: 0,
            focused: false,
        }
    }
}

impl Component for Detail {
    fn register_action_handler(&mut self, tx: UnboundedSender<Action>) -> Result<()> {
        self.action_tx = Some(tx);
        Ok(())
    }

    fn register_config_handler(&mut self, config: Config) -> Result<()> {
        self.config = config;
        Ok(())
    }

    fn update(&mut self, action: &Action) -> Result<Option<Action>> {
        // TODO: handle LicenseLoaded, scroll actions, DownloadLicense
        let _ = action;
        Ok(None)
    }

    fn draw(&mut self, _frame: &mut Frame, _area: Rect) -> Result<()> {
        // TODO: render Paragraph with line-wrapped license body + metadata block
        Ok(())
    }
}
