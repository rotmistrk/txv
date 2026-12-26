//! TabSegment — one tab's text as laid out on the bar, with where its
//! status word and badge are (recorded while the text is built).

use super::face_columns::FaceColumns;

/// A tab's place in the visible run, its text, and its coloured parts.
#[derive(Default)]
pub(crate) struct TabSegment {
    /// Position among the visible tabs.
    pub(crate) order_idx: usize,
    pub(crate) text: String,
    /// Width of `text` in characters.
    pub(crate) len: usize,
    /// Where the status word and the badge are inside `text`.
    pub(crate) columns: FaceColumns,
}
