#![allow(dead_code, unused_imports)]

use color_eyre::Result;
use ratatui::layout::Size;
use tokio::sync::mpsc::{self, UnboundedReceiver, UnboundedSender};

use crate::{
    action::Action,
    api::GithubClient,
    components::{
        browser::Browser, current::CurrentLicense, detail::Detail, help::Help, search::SearchBar,
        status_bar::StatusBar, Component,
    },
    config::Config,
    tui::{self, EventHandler, Tui},
};

// Convenience macro to iterate a heterogeneous list of &mut dyn Component.
// This avoids a Box<dyn Component> allocation just for the init pass.
macro_rules! component_list_mut {
    ($($c:expr),+) => {
        [
            $( &mut $c as &mut dyn Component ),+
        ]
    };
}

pub struct App {
    config: Config,
    client: GithubClient,

    // Action channel — shared with all components.
    action_tx: UnboundedSender<Action>,
    action_rx: UnboundedReceiver<Action>,

    // Components
    browser: Browser,
    detail: Detail,
    search: SearchBar,
    help: Help,
    current_license: CurrentLicense,
    status_bar: StatusBar,

    should_quit: bool,
}

impl App {
    /// Construct and wire up all components.
    pub fn new(config: Config) -> Result<Self> {
        let client = GithubClient::new(config.github_token.clone())?;

        let (action_tx, action_rx) = mpsc::unbounded_channel();

        let mut browser = Browser::new();
        let mut detail = Detail::new();
        let mut search = SearchBar::new();
        let mut help = Help::new();
        let mut current_license = CurrentLicense::new();
        let mut status_bar = StatusBar::new();

        // Register action handlers so components can fire actions asynchronously.
        for component in
            component_list_mut!(browser, detail, search, help, current_license, status_bar)
        {
            component.register_action_handler(action_tx.clone())?;
            component.register_config_handler(config.clone())?;
        }

        Ok(Self {
            config,
            client,
            action_tx,
            action_rx,
            browser,
            detail,
            search,
            help,
            current_license,
            status_bar,
            should_quit: false,
        })
    }

    /// Main entry point — runs the event loop until the user quits.
    pub async fn run(&mut self) -> Result<()> {
        let mut terminal = tui::init()?;
        let _events = EventHandler::new(self.config.tick_rate, self.config.frame_rate);
        let size = terminal.size()?;
        let init_size = Size::new(size.width, size.height);

        // One-time init for all components.
        for component in component_list_mut!(
            self.browser,
            self.detail,
            self.search,
            self.help,
            self.current_license,
            self.status_bar
        ) {
            component.init(init_size)?;
        }

        // Trigger initial license fetch.
        let _ = self.action_tx.send(Action::FetchLicenses);

        // Main loop.
        loop {
            // 1. Poll for a crossterm event, convert it to an Action via components.
            // TODO: let event = events.next().await?;
            // TODO: for each component, call handle_events(Some(event.clone()))
            //       and send any returned Action into action_tx.

            // 2. Drain the action channel.
            // TODO: while let Ok(action) = self.action_rx.try_recv() { ... }

            // 3. Dispatch Action::FetchLicenses / Action::FetchLicense to the async client,
            //    spawning tokio tasks that send LicensesLoaded / LicenseLoaded back.

            // 4. On Action::Render, call terminal.draw(|f| self.render(f)).

            if self.should_quit {
                break;
            }
        }

        tui::restore(&mut terminal)?;
        Ok(())
    }

    /// Draw all components into the current frame.
    fn render(&mut self, frame: &mut ratatui::Frame) {
        // TODO: compute layout areas and call each component's draw()
        let _ = frame;
    }
}
