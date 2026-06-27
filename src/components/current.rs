#![allow(dead_code, unused_imports)]

use color_eyre::Result;
use ratatui::{layout::Rect, Frame};
use tokio::sync::mpsc::UnboundedSender;

use super::Component;
use crate::{action::Action, config::Config};

/// Reads and displays the `LICENSE` file in the current working directory.
/// Emits `Action::DetectCurrentLicense` on init and receives the result via
/// `Action::CurrentLicenseDetected`.
pub struct CurrentLicense {
    action_tx: Option<UnboundedSender<Action>>,
    config: Config,
    /// Raw content of the detected license file, or None if absent.
    license_text: Option<String>,
    scroll_offset: u16,
    visible: bool,
}

impl CurrentLicense {
    pub fn new() -> Self {
        Self {
            action_tx: None,
            config: Config::default(),
            license_text: None,
            scroll_offset: 0,
            visible: false,
        }
    }
}

impl Component for CurrentLicense {
    fn register_action_handler(&mut self, tx: UnboundedSender<Action>) -> Result<()> {
        self.action_tx = Some(tx);
        Ok(())
    }

    fn register_config_handler(&mut self, config: Config) -> Result<()> {
        self.config = config;
        Ok(())
    }

    fn init(&mut self, _area: ratatui::layout::Size) -> Result<()> {
        // TODO: fire DetectCurrentLicense via action_tx
        Ok(())
    }

    fn update(&mut self, action: &Action) -> Result<Option<Action>> {
        // TODO: handle ShowCurrentLicense, CurrentLicenseDetected, scroll
        let _ = action;
        Ok(None)
    }

    fn draw(&mut self, _frame: &mut Frame, _area: Rect) -> Result<()> {
        // TODO: render modal or side pane with license_text
        Ok(())
    }
}
