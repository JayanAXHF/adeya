#![allow(dead_code, unused_imports)]

use std::time::Duration;

use color_eyre::Result;
use crossterm::{
    event::{
        self, DisableMouseCapture, EnableMouseCapture, Event as CrosstermEvent, EventStream,
        KeyEvent, MouseEvent,
    },
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use futures::{FutureExt, StreamExt};
use ratatui::{backend::CrosstermBackend, Terminal};
use tokio::{
    select,
    sync::mpsc::{self, UnboundedReceiver, UnboundedSender},
    task::JoinHandle,
    time::{interval, Interval},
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
    /// Paste
    Paste(String),
    /// Internal error from the event reader task.
    Error,
}

/// Owns the raw terminal and a background task that produces `Event`s.
pub struct EventHandler {
    sender: UnboundedSender<Event>,
    receiver: UnboundedReceiver<Event>,
    task: JoinHandle<Result<()>>,
}

impl EventHandler {
    /// Spawn the crossterm event-reader loop. Fires `Tick` and `Render` at their
    /// configured rates and forwards all crossterm events.
    pub fn new(tick_rate: u64, frame_rate: u64) -> Self {
        let (sender, receiver) = mpsc::unbounded_channel();
        let tx = sender.clone();
        // TODO: spawn a tokio task that selects over:
        //   - a tick interval (Duration::from_millis(tick_rate))
        //   - a render interval (Duration::from_millis(frame_rate))
        //   - EventStream::new() for crossterm events
        // For now, return a placeholder handle.
        let task = tokio::spawn(async move {
            let mut tick_interval = interval(Duration::from_millis(tick_rate));
            let mut frame_interval = interval(Duration::from_millis(frame_rate));
            let mut event_stream = EventStream::new();
            loop {
                let event = select! {
                    _ = tick_interval.tick() => Event::Tick,
                    _ = frame_interval.tick() => Event::Render,
                    kevent = event_stream.next().fuse() => {
                        match kevent {
                            Some(Ok(event)) =>  {
                                match event {
                                    event::Event::Key(k) => Event::Key(k),
                                    event::Event::Mouse(m) => Event::Mouse(m),
                                    event::Event::FocusGained => Event::FocusGained,
                                    event::Event::FocusLost => Event::FocusLost,
                                    event::Event::Resize(x, y) => Event::Resize(x, y),
                                    event::Event::Paste(x) => Event::Paste(x),

                                }
                            },
                            Some(Err(..)) => Event::Error,
                            None => break
                        }
                    },
                };
                tx.send(event)?;
            }
            Ok(())
        });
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
