//! TabSegment — one tab's text as laid out on the bar, with where its
//! badge starts (recorded while the text is built).

/// A tab's place in the visible run, its text, and its badge column.
pub(crate) struct TabSegment {
    /// Position among the visible tabs.
    pub(crate) order_idx: usize,
    pub(crate) text: String,
    /// Width of `text` in characters.
    pub(crate) len: usize,
    /// Column of the badge inside `text`, if the tab has one.
    pub(crate) badge_at: Option<usize>,
}
