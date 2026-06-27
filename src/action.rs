#![allow(dead_code)]

use serde::{Deserialize, Serialize};
use strum::Display;

use crate::api::types::License;

/// Every state transition in the application is represented as an `Action`.
/// Components consume actions in their `update` method and may produce further actions.
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone, PartialEq, Eq, Display, Serialize, Deserialize)]
pub enum Action {
    // ── Infrastructure ─────────────────────────────────────────────────────
    Tick,
    Render,
    Resize(u16, u16),
    Quit,
    ClearScreen,
    Error(String),

    // ── Navigation ─────────────────────────────────────────────────────────
    FocusNext,
    FocusPrev,
    SelectNext,
    SelectPrev,
    PageDown,
    PageUp,
    Confirm,
    Cancel,

    // ── Modes / overlays ────────────────────────────────────────────────────
    ToggleHelp,
    ToggleSearch,
    ShowCurrentLicense,
    ShowBrowser,

    // ── Search ──────────────────────────────────────────────────────────────
    SearchInput(String),
    SearchClear,
    SearchSubmit,

    // ── API ─────────────────────────────────────────────────────────────────
    /// Trigger a fetch of the full license list from the API sources.
    FetchLicenses,
    /// Payload delivered by the async task once the list has been fetched.
    LicensesLoaded(Vec<License>),
    /// Trigger a fetch of a single license by its SPDX key.
    FetchLicense(String),
    /// Payload delivered by the async task for a single license.
    LicenseLoaded(License),

    // ── Project operations ───────────────────────────────────────────────────
    /// Download selected license and write it to `./LICENSE` in the cwd.
    DownloadLicense(String),
    /// Detect and load the LICENSE file in the current working directory.
    DetectCurrentLicense,
    /// Payload: raw text of the detected project license (or an error string).
    CurrentLicenseDetected(Option<String>),
}
