#![allow(dead_code, unused_imports)]

use color_eyre::Result;
use crossterm::event::{KeyEvent, MouseEvent};
use ratatui::{
    layout::{Rect, Size},
    Frame,
};
use tokio::sync::mpsc::UnboundedSender;

use crate::{action::Action, config::Config, tui::Event};

pub mod browser;
pub mod current;
pub mod detail;
pub mod help;
pub mod search;
pub mod status_bar;

/// A self-contained UI component that owns its state, handles events,
/// and knows how to render itself into a `Rect`.
pub trait Component {
    /// Called once after construction so the component can store a sender
    /// and fire `Action`s back into the event loop at any time.
    fn register_action_handler(&mut self, tx: UnboundedSender<Action>) -> Result<()> {
        let _ = tx;
        Ok(())
    }

    /// Called once after construction so the component has access to
    /// global configuration.
    fn register_config_handler(&mut self, config: Config) -> Result<()> {
        let _ = config;
        Ok(())
    }

    /// One-time initialisation with the initial terminal size.
    fn init(&mut self, area: Size) -> Result<()> {
        let _ = area;
        Ok(())
    }

    /// Default implementation dispatches to the appropriate key/mouse handler.
    fn handle_events(&mut self, event: Option<Event>) -> Result<Option<Action>> {
        match event {
            Some(Event::Key(key)) => self.handle_key_event(key),
            Some(Event::Mouse(mev)) => self.handle_mouse_event(mev),
            _ => Ok(None),
        }
    }

    fn handle_key_event(&mut self, key: KeyEvent) -> Result<Option<Action>> {
        let _ = key;
        Ok(None)
    }

    fn handle_mouse_event(&mut self, mouse: MouseEvent) -> Result<Option<Action>> {
        let _ = mouse;
        Ok(None)
    }

    /// Receive an `Action` and update internal state. May return a follow-up action.
    fn update(&mut self, action: &Action) -> Result<Option<Action>> {
        let _ = action;
        Ok(None)
    }

    /// Render the component into `area`. **Required.**
    fn draw(&mut self, frame: &mut Frame, area: Rect) -> Result<()>;
}
