//! DropdownSource for tab panel dropdown.

use txv_core::prelude::*;

use super::tab_entry::TabEntry;
use crate::dropdown_source::DropdownSource;
use crate::tab_bar::TabFace;

/// Source for the tab dropdown menu.
pub(crate) struct TabDropdownSource {
    entries: Vec<TabEntry>,
}

impl TabDropdownSource {
    /// One entry per face, in the given order: its text, badge apart.
    pub(crate) fn from_faces<'a>(faces: impl Iterator<Item = &'a TabFace>) -> Self {
        let entries = faces
            .map(|f| TabEntry {
                label: f.text_without_badge(),
                dirty: f.dirty,
                badge: f.badge.clone(),
                badge_style: f.badge_style,
            })
            .collect();
        Self { entries }
    }
}

impl DropdownSource for TabDropdownSource {
    fn len(&self) -> usize {
        self.entries.len()
    }

    fn label(&self, idx: usize) -> &str {
        self.entries.get(idx).map(|e| e.label.as_str()).unwrap_or("")
    }

    fn badge(&self, idx: usize) -> Option<(&str, Style)> {
        let entry = self.entries.get(idx)?;
        if let Some(ref badge_text) = entry.badge {
            let style = entry
                .badge_style
                .unwrap_or_else(|| Style::new(palette().style(StyleId::Dim).fg(), Color::Transparent));
            return Some((badge_text.as_str(), style));
        }
        if entry.dirty {
            let fg = palette().style(StyleId::StateWarning).fg();
            Some(("•", Style::new(fg, Color::Transparent)))
        } else {
            None
        }
    }
}
