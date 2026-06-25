#![allow(dead_code, unused_imports)]

use std::time::Duration;

use color_eyre::Result;
use crossterm::{
    event::{
        DisableMouseCapture, EnableMouseCapture, Event as CrosstermEvent, EventStream, KeyEvent,
        MouseEvent,
    },
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use futures::{FutureExt, StreamExt};
use ratatui::{backend::CrosstermBackend, Terminal};
use tokio::{
    sync::mpsc::{self, UnboundedReceiver, UnboundedSender},
    task::JoinHandle,
};

pub type Tui = Terminal<CrosstermBackend<std::io::Stderr>>;

/// All events that flow through the main event loop.
#[derive(Debug, Clone)]
pub enum Event {
    /// Regular heartbeat — fired every `tick_rate` ms.
    Tick,
    /// Redraw signal — fired every `frame_rate` ms.
    Render,
    /// Terminal was resized.
    Resize(u16, u16),
    /// A crossterm keyboard event.
    Key(KeyEvent),
    /// A crossterm mouse event.
    Mouse(MouseEvent),
    /// Focussed/unfocused.
    FocusGained,
    FocusLost,
    /// Internal error from the event reader task.
    Error,
}

/// Owns the raw terminal and a background task that produces `Event`s.
pub struct EventHandler {
    sender: UnboundedSender<Event>,
    receiver: UnboundedReceiver<Event>,
    task: JoinHandle<()>,
}

impl EventHandler {
    /// Spawn the crossterm event-reader loop. Fires `Tick` and `Render` at their
    /// configured rates and forwards all crossterm events.
    pub fn new(tick_rate: u64, frame_rate: u64) -> Self {
        let (sender, receiver) = mpsc::unbounded_channel();
        let _tx = sender.clone();
        let _tick_rate = tick_rate;
        let _frame_rate = frame_rate;
        // TODO: spawn a tokio task that selects over:
        //   - a tick interval (Duration::from_millis(tick_rate))
        //   - a render interval (Duration::from_millis(frame_rate))
        //   - EventStream::new() for crossterm events
        // For now, return a placeholder handle.
        let task = tokio::spawn(async move { todo!("implement event-reader loop") });
        Self {
            sender,
            receiver,
            task,
        }
    }

    /// Receive the next event (called from the main loop).
    pub async fn next(&mut self) -> Result<Event> {
        self.receiver
            .recv()
            .await
            .ok_or_else(|| color_eyre::eyre::eyre!("event channel closed"))
    }
}

/// Enter raw mode and the alternate screen.
pub fn init() -> Result<Tui> {
    enable_raw_mode()?;
    let mut stderr = std::io::stderr();
    execute!(stderr, EnterAlternateScreen, EnableMouseCapture)?;
    let backend = CrosstermBackend::new(stderr);
    Ok(Terminal::new(backend)?)
}

/// Restore the terminal to its previous state.
pub fn restore(terminal: &mut Tui) -> Result<()> {
    disable_raw_mode()?;
    execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen,
        DisableMouseCapture
    )?;
    terminal.show_cursor()?;
    Ok(())
}
