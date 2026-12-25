//! TabFace — the parts one tab shows, kept apart and joined only to draw:
//! `kind│name│title • │status badge` (the index is drawn in front by the
//! bar). Nothing reads the joined text back.

use txv_core::prelude::*;

use super::draw::truncate_title;
use crate::tab_label::TabLabel;

/// Longest kind shown, in characters (a file name can be a tab's kind).
const KIND_MAX: usize = 60;
/// Longest name shown, in characters.
const NAME_MAX: usize = 24;
/// Longest view title shown, in characters.
const TITLE_MAX: usize = 40;

/// One tab's label, view title, status, badge and dirty mark.
#[derive(Clone, Debug)]
pub(crate) struct TabFace {
    pub(crate) label: TabLabel,
    /// What the view calls itself now (a terminal's OSC title).
    pub(crate) title: String,
    /// The application's word for the tab's state (`working`).
    pub(crate) status: String,
    pub(crate) badge: Option<String>,
    pub(crate) badge_style: Option<Style>,
    pub(crate) dirty: bool,
}

impl TabFace {
    pub(crate) fn new(label: TabLabel) -> Self {
        Self {
            label,
            title: String::new(),
            status: String::new(),
            badge: None,
            badge_style: None,
            dirty: false,
        }
    }

    /// Everything but the badge: `kind│name│title •` and `│status`.
    pub(crate) fn text_without_badge(&self) -> String {
        let sep = glyphs().chrome().label_separator();
        let mut parts = vec![truncate_title(self.label.kind(), KIND_MAX)];
        if let Some(name) = self.label.name() {
            parts.push(truncate_title(name, NAME_MAX));
        }
        if !self.title.is_empty() {
            parts.push(truncate_title(&self.title, TITLE_MAX));
        }
        let mut text = parts.join(sep);
        if self.dirty {
            text.push_str(" •");
        }
        if !self.status.is_empty() {
            text.push_str(sep);
            text.push_str(&self.status);
        }
        text
    }

    /// The badge as drawn after the text (with its leading space), or "".
    pub(crate) fn badge_text(&self) -> String {
        match &self.badge {
            Some(badge) if !badge.is_empty() => format!(" {badge}"),
            _ => String::new(),
        }
    }

    /// The whole text of the tab, badge last.
    pub(crate) fn text(&self) -> String {
        format!("{}{}", self.text_without_badge(), self.badge_text())
    }
}
