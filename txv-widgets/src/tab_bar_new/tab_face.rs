//! TabFace — the parts one tab shows, kept apart and joined only to draw:
//! `kind│name│title • │status badge` (the index is drawn in front by the
//! bar). Nothing reads the joined text back.

use txv_core::prelude::*;

use super::draw::truncate_title;
use super::face_columns::FaceColumns;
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
    /// The status word's colour (`None`: the tab's own).
    pub(crate) status_style: Option<Style>,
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
            status_style: None,
            badge: None,
            badge_style: None,
            dirty: false,
        }
    }

    /// Everything but the badge: `kind│name│title •` and `│status`.
    pub(crate) fn text_without_badge(&self) -> String {
        format!("{}{}", self.head(), self.status_text())
    }

    /// `kind│name│title •`: the label, the view's title and the dirty mark.
    pub(crate) fn head(&self) -> String {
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
        text
    }

    /// `│status`, or "" without a status.
    pub(crate) fn status_text(&self) -> String {
        match self.status.is_empty() {
            true => String::new(),
            false => format!("{}{}", glyphs().chrome().label_separator(), self.status),
        }
    }

    /// Where the status word and the badge start in `head` + `status_text`
    /// + `badge_text`, counted from `start`, and the word's length.
    pub(crate) fn columns(&self, start: usize) -> FaceColumns {
        let head = start + self.head().chars().count();
        let sep = glyphs().chrome().label_separator().chars().count();
        let status = (!self.status.is_empty()).then(|| (head + sep, self.status.chars().count()));
        let after = head + self.status_text().chars().count();
        // The badge text starts with a space; the glyph comes after it.
        let badge = self.badge.as_ref().filter(|b| !b.is_empty()).map(|_| after + 1);
        FaceColumns { status, badge }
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
