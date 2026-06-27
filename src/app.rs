#![allow(dead_code, unused_imports)]

use std::sync::Arc;

use color_eyre::{eyre, Result};
use ratatui::crossterm::event::{KeyEvent, KeyEventKind};
use ratatui::layout::Size;
use tokio::sync::mpsc::{self, UnboundedReceiver, UnboundedSender};
use tokio_util::sync::CancellationToken;
use tracing::info;

use crate::{
    action::Action,
    api::GithubClient,
    components::{
        browser::Browser, current::CurrentLicense, detail::Detail, help::Help, search::SearchBar,
        status_bar::StatusBar, Component,
    },
    config::Config,
    ct_event,
    tui::{self, Event, EventHandler, Tui},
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
    client: Arc<GithubClient>,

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
            client: Arc::new(client),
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
        let cancel_token = CancellationToken::new();
        let mut events = EventHandler::new(
            self.config.tick_rate,
            self.config.frame_rate,
            cancel_token.clone(),
        );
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

        let _ = self.action_tx.send(Action::FetchLicenses);

        // Main loop.
        loop {
            let event = events.next().await?;
            if let Event::Render = event {
                self.action_tx.send(Action::Render)?;
            }
            for component in component_list_mut!(
                self.browser,
                self.detail,
                self.search,
                self.help,
                self.current_license,
                self.status_bar
            ) {
                if let Some(action) = component.handle_events(Some(event.clone()))? {
                    self.action_tx.send(action)?;
                }
            }
            if let Some(action) = self.handle_event(event)? {
                self.action_tx.send(action)?;
            }

            // 2. Drain the action channel.
            while let Ok(action) = self.action_rx.try_recv() {
                info!(?action);
                use Action::*;
                for component in component_list_mut!(
                    self.browser,
                    self.detail,
                    self.search,
                    self.help,
                    self.current_license,
                    self.status_bar
                ) {
                    if let Some(action) = component.update(&action)? {
                        self.action_tx.send(action)?;
                    }
                }
                match action {
                    Render => {
                        terminal.draw(|f| self.render(f))?;
                    }
                    FetchLicenses => {
                        let action_tx = self.action_tx.clone();
                        let client = self.client.clone();
                        tokio::spawn(async move {
                            let licenses = client.fetch_all_licenses().await?;
                            action_tx.send(LicensesLoaded(licenses))?;
                            eyre::Ok(())
                        });
                    }
                    FetchLicense(query) => {
                        let action_tx = self.action_tx.clone();
                        let client = self.client.clone();

                        tokio::spawn(async move {
                            let license = client.fetch_license(&query).await?;
                            match license {
                                Some(license) => {
                                    action_tx.send(LicenseLoaded(license))?;
                                }
                                None => {
                                    action_tx
                                        .send(Error(format!("License {query} does not exist")))?;
                                }
                            }
                            eyre::Ok(())
                        });
                    }
                    Quit => self.should_quit = true,
                    _ => {}
                };
            }

            if self.should_quit {
                cancel_token.cancel();
                break;
            }
        }

        tui::restore(&mut terminal)?;
        Ok(())
    }

    /// Draw all components into the current frame.
    fn render(&mut self, frame: &mut ratatui::Frame) {
        for component in component_list_mut!(
            self.browser,
            self.detail,
            self.search,
            self.help,
            self.current_license,
            self.status_bar
        ) {
            if let Err(e) = component.draw(frame, frame.area()) {
                let _ = self.action_tx.send(Action::Error(e.to_string()));
            }
        }
    }

    fn handle_event(&mut self, event: Event) -> Result<Option<Action>> {
        let result = match event {
            Event::Key(k) if k.kind == KeyEventKind::Press => {
                match ratatui::crossterm::event::Event::Key(k) {
                    ct_event!(key press CONTROL-'c') => Some(Action::Quit),
                    _ => None,
                }
            }
            _ => None,
        };
        Ok(result)
    }
}
