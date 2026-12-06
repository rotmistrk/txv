//! Building an `EditorView`: empty, from text, from a file, or with an
//! application delegate.

use std::path::{Path, PathBuf};

use txv_core::prelude::*;

use super::delegate::{EditorViewDelegate, NullDelegate};
use super::{file_title, EditorView};
use crate::editor::Editor;
use crate::highlight::{extension_from_path, HighlightCache, Highlighter};

impl Default for EditorView<NullDelegate> {
    fn default() -> Self {
        Self::new()
    }
}

impl EditorView<NullDelegate> {
    /// Create an empty editor view.
    pub fn new() -> Self {
        Self::with_delegate(NullDelegate)
    }

    /// Create from text content.
    pub fn from_text(content: &str) -> Self {
        let mut v = Self::new();
        v.editor.replace_content(content);
        v
    }

    /// Open a file. Returns io::Error if file cannot be read.
    pub fn open(path: &Path) -> std::io::Result<Self> {
        let editor = Editor::open(path)?;
        let ext = extension_from_path(path).to_string();
        let mut view = Self {
            group: GroupState::new(ViewOptions::default().with_focusable()),
            editor,
            path: path.to_path_buf(),
            highlighter: Highlighter::new(),
            hl_cache: HighlightCache::new(&ext),
            delegate: NullDelegate,
            cmdline_active: false,
            cmdline_prefix: ':',
            match_count: 0,
            tick_count: 0,
            row_offset: (usize::MAX, 0),
        };
        view.group.set_title(file_title(path));
        Ok(view)
    }
}

impl<D: EditorViewDelegate> EditorView<D> {
    /// Create with a specific delegate.
    pub fn with_delegate(delegate: D) -> Self {
        Self {
            group: GroupState::new(ViewOptions::default().with_focusable()),
            editor: Editor::from_text(""),
            path: PathBuf::new(),
            highlighter: Highlighter::new(),
            hl_cache: HighlightCache::new(""),
            delegate,
            cmdline_active: false,
            cmdline_prefix: ':',
            match_count: 0,
            tick_count: 0,
            row_offset: (usize::MAX, 0),
        }
    }
}
