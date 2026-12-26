//! FaceColumns — where a tab's status word and badge start in its text.

/// Columns inside a tab's drawn text, recorded while it is built.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct FaceColumns {
    /// Column and length of the status word.
    pub(crate) status: Option<(usize, usize)>,
    /// Column of the badge glyph.
    pub(crate) badge: Option<usize>,
}
