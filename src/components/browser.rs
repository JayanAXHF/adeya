#![allow(dead_code, unused_imports)]

use color_eyre::Result;
use ratatui::{
    buffer::Buffer,
    layout::Rect,
    macros::{self, span},
    style::{Style, Stylize},
    widgets::{Paragraph, Widget},
    Frame,
};
use ratatui_layout::{
    list::{ListItems, VirtualList, VirtualListState},
    VisibleSelection,
};
use tokio::sync::mpsc::UnboundedSender;
use tracing::{info, instrument};

use super::Component;
use crate::{action::Action, api::types::License, config::Config, ct_event, tui::Event};

/// Scrollable list of all available licenses fetched from the API sources.
/// Responsible for: rendering the list, handling list navigation keys,
/// and emitting `Action::FetchLicense(key)` when a license is selected.
pub struct Browser {
    action_tx: Option<UnboundedSender<Action>>,
    config: Config,
    /// Cached full list (populated after `Action::LicensesLoaded`).
    licenses: LicenseRows,
    /// Index of the highlighted row.
    selected: usize,
    /// Whether this panel currently holds keyboard focus.
    focused: bool,
    /// List related data
    list_states: ListStates,
}

#[derive(Default)]
pub struct ListStates {
    selection: VisibleSelection<usize>,
    list_state: VirtualListState,
}

#[derive(Default)]
struct LicenseRows {
    licenses: Vec<License>,
}

impl ListItems for LicenseRows {
    fn len(&self) -> usize {
        self.licenses.len()
    }
    fn is_empty(&self) -> bool {
        self.len() == 0
    }
    fn render_item(
        &mut self,
        index: usize,
        area: Rect,
        buf: &mut Buffer,
        ctx: ratatui_layout::list::ListItemContext,
    ) {
        let license = &self.licenses[index];
        let name = license.name();
        let key = license.key();
        let desc = match license {
            License::Spdx(..) => "Click to see full license text.".to_string(),
            License::Github(l) => l
                .description
                .clone()
                .unwrap_or("Click to see full license text.".to_string()),
        };
        let source = license.source();
        let source_style = match source {
            crate::api::types::LicenseSource::Spdx => Style::new().black().on_magenta(),
            crate::api::types::LicenseSource::Github => Style::new().black().on_green(),
        };
        let top = ratatui::macros::line![
            span!(name).bold(),
            " ",
            span!(source_style; " {} ", source.as_ref())
        ];
        let middle = macros::line![span!(key).dim(), "  ", span!(desc)];
        let mut para = Paragraph::new(vec![top, middle]);
        if ctx.render.state.selected {
            para = para.style(Style::new().reversed());
        }
        para.render(area, buf);
    }
    fn height_for_width(
        &self,
        _index: usize,
        _width: u16,
        _ctx: ratatui_layout::MeasureContext,
    ) -> u16 {
        3
    }
}

impl Browser {
    pub fn new() -> Self {
        Self {
            action_tx: None,
            config: Config::default(),
            licenses: Vec::new().into(),
            selected: 0,
            focused: true,
            list_states: Default::default(),
        }
    }
    #[instrument(skip(self))]
    fn move_selection(&mut self, delta: isize) {
        let visible_ids = self.licenses.licenses.len();
        let v_id_vec: Vec<usize> = (0..visible_ids).collect();
        info!(vid_len =?v_id_vec.len() );
        self.list_states.selection.move_by(delta, &v_id_vec);
    }

    const fn scroll_viewport(&mut self, delta: isize) {
        self.list_states.list_state.scroll_viewport_by(delta);
    }

    fn sync_selection(&mut self) {
        self.list_states
            .list_state
            .select(self.list_states.selection.position());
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

    #[instrument(skip(self))]
    fn handle_events(&mut self, event: Option<Event>) -> Result<Option<Action>> {
        // TODO: navigate list, trigger selection
        info!(?event);
        info!(selected = ?self.list_states.list_state.selected());
        if event.is_none() {
            return Ok(None);
        }
        let event = event.unwrap();
        match event {
            Event::Key(k) if k.is_press() => {
                let event = ratatui::crossterm::event::Event::Key(k);
                match event {
                    ct_event!(key press 'j') => {
                        self.move_selection(1);
                    }
                    ct_event!(key press 'k') => {
                        self.move_selection(-1);
                    }
                    _ => {}
                }
            }
            _ => {}
        }

        Ok(None)
    }

    fn update(&mut self, action: &Action) -> Result<Option<Action>> {
        use Action::*;
        match action {
            Action::LicensesLoaded(licenses) => {
                info!(len = ?licenses.len());
                self.licenses = licenses.to_vec().into();
            }
            Action::Tick => {}
            _ => {}
        };
        Ok(None)
    }

    fn draw(&mut self, frame: &mut Frame, area: Rect) -> Result<()> {
        let buf = frame.buffer_mut();
        self.sync_selection();
        let list = VirtualList::new().scroll_padding(1);
        list.render(
            area,
            buf,
            &mut self.list_states.list_state,
            &mut self.licenses,
        );
        Ok(())
    }
}

impl std::ops::DerefMut for LicenseRows {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.licenses
    }
}

impl std::ops::Deref for LicenseRows {
    type Target = Vec<License>;

    fn deref(&self) -> &Self::Target {
        &self.licenses
    }
}

impl From<Vec<License>> for LicenseRows {
    fn from(value: Vec<License>) -> Self {
        Self { licenses: value }
    }
}
