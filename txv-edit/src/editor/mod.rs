//! Editor — cursor, mode, command execution over a PieceTable buffer.

mod accessors;
mod action_list_edit;
mod action_list_motion;
pub mod action_table;
mod clipboard;
pub mod command;
mod cursor_clamp;
pub mod default_key_source;
pub mod default_keys;
mod dispatch_complete;
mod dispatch_edit;
mod dispatch_search;
mod dispatch_visual;
mod dispatch_yank;
mod editing;
mod editing_insert;
mod editing_lines;
#[cfg(test)]
mod editing_utf8_tests;
pub mod ephemeral;
pub mod ephemeral_range;
pub mod ex;
pub mod ex_commands;
pub mod ex_complete;
mod ex_execute;
mod ex_execute_range;
mod ex_write;
#[cfg(test)]
mod ex_write_tests;
mod execute;
pub mod highlight_state;
mod indent;
pub mod key_source;
pub mod keymap;
#[cfg(test)]
mod keymap_pending_tests;
pub mod keymap_table;
#[cfg(test)]
mod keymap_table_tests;
#[cfg(test)]
mod keymap_visual_tests;
pub mod motions;
mod movement;
pub mod options;
pub mod save;
mod search;
mod set_option;
mod visual;
mod visual_block;

use std::collections::HashMap;
use std::path::Path;
use std::sync::{Arc, Mutex, MutexGuard};

use crate::buffer::PieceTable;
use crate::editor::ex_complete::ExCompleter;
use crate::shared_register::RegisterHandle;
use txv_core::clipboard_ring::ClipboardHandle;

pub use self::ex_commands::command_names;

use self::command::Command;
use self::ephemeral::EphemeralHighlights;
use self::highlight_state::HighlightState;
use self::keymap::EditorMode;
use self::keymap_table::TableKeymap;
pub use self::options::EditorOptions;

/// Result of executing a command.
#[derive(Debug, PartialEq, Eq)]
pub enum EditorAction {
    None,
    CursorMoved,
    ContentChanged,
    SaveRequested,
    /// `:w NAME`: write the buffer to NAME (`force`: replace it if it
    /// exists; `quit`: close afterwards). The buffer keeps its file name.
    WriteTo {
        path: String,
        force: bool,
        quit: bool,
    },
    CloseRequested,
    ForceCloseRequested,
    ModeChanged,
    OpenFile(String),
    ShellOutput(String),
    SetGlobal(String),
    Diff(String),
    NoDiff,
    NoBlame,
    Revert,
    LspGotoDefinition,
    LspGotoShow,
    LspFindReferences,
    LspHover,
    LspCompletion,
    /// Forward unrecognized : command to app-level M-x dispatch.
    AppCommand(String),
    /// A key bound by the application (`Command::AppKey`): run its token.
    AppKey(String),
    /// :split [file] — horizontal split
    Split(String),
    /// :vsplit [file] — vertical split
    Vsplit(String),
    /// :only — close split
    Only,
    /// :fmt [args] — format entire file via LSP (the app may use the args)
    LspFormat(String),
    /// :fmt with visual range — format selection via LSP
    LspFormatRange(usize, usize),
    /// :fmt! — format using built-in formatter (bypass LSP)
    BuiltinFormat(String),
}

/// The editor core — buffer + cursor + mode + registers + search.
pub struct Editor {
    pub(crate) buffer: Arc<Mutex<PieceTable>>,
    pub(crate) cursor_line: usize,
    pub(crate) cursor_col: usize,
    /// Sticky column: remembered column for vertical movement.
    pub(crate) desired_col: Option<usize>,
    pub(crate) mode: EditorMode,
    pub(crate) keymap: TableKeymap,
    pub(crate) shared_register: RegisterHandle,
    pub(crate) clipboard: Option<ClipboardHandle>,
    pub(crate) viewport_scroll: usize,
    pub(crate) viewport_height: usize,
    pub(crate) viewport_width: usize,
    pub(crate) h_scroll: usize,
    pub(crate) visual_anchor: Option<(usize, usize)>,
    /// Last visual selection line range (for '< '> marks in ex commands).
    pub(crate) last_visual_lines: Option<(usize, usize)>,
    pub(crate) search_pattern: String,
    pub(crate) search_direction_forward: bool,
    /// Cursor position before incremental search started (for elastic backspace).
    pub(crate) incsearch_origin: Option<(usize, usize)>,
    pub(crate) ex_completer: ex_complete::ExCompleter,
    pub(crate) last_find: Option<(char, char)>,
    pub(crate) last_command: Option<Command>,
    pub(crate) status: String,
    pub(crate) options: EditorOptions,
    pub(crate) highlight: Option<HighlightState>,
    pub(crate) ephemeral: EphemeralHighlights,
    /// Vim-style local marks (a-z): char → (line, col).
    pub(crate) marks: HashMap<char, (usize, usize)>,
    /// Pending block insert: (start_line, end_line, start_col) saved when I is pressed in block mode.
    pub(crate) pending_block_insert: Option<(usize, usize, usize)>,
}

impl Editor {
    pub fn cursor_line(&self) -> usize {
        self.cursor_line
    }
    pub fn set_cursor_line(&mut self, v: usize) {
        self.cursor_line = v;
    }
    pub fn cursor_col(&self) -> usize {
        self.cursor_col
    }
    pub fn set_cursor_col(&mut self, v: usize) {
        self.cursor_col = v;
    }
    pub fn set_viewport_height(&mut self, v: usize) {
        self.viewport_height = v;
    }
    pub fn set_viewport_width(&mut self, v: usize) {
        self.viewport_width = v;
    }
    pub fn mode(&self) -> EditorMode {
        self.mode
    }
    pub fn set_mode(&mut self, v: EditorMode) {
        self.mode = v;
    }
    pub fn register(&self) -> String {
        self.shared_register
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .text()
            .to_string()
    }
    pub fn register_linewise(&self) -> bool {
        self.shared_register
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .linewise()
    }
    pub fn register_block(&self) -> bool {
        self.shared_register.lock().unwrap_or_else(|p| p.into_inner()).block()
    }
    pub fn set_register(&mut self, text: String, linewise: bool, block: bool) {
        let mut reg = self.shared_register.lock().unwrap_or_else(|p| p.into_inner());
        reg.text = text;
        reg.linewise = linewise;
        reg.block = block;
    }
    pub fn status(&self) -> &str {
        &self.status
    }

    pub fn open(path: &Path) -> std::io::Result<Self> {
        let buffer = PieceTable::from_file(path.to_str().unwrap_or(""))?;
        Ok(Self::with_buffer(buffer))
    }

    pub fn from_text(content: &str) -> Self {
        Self::with_buffer(PieceTable::from_text(content))
    }

    fn with_buffer(buffer: PieceTable) -> Self {
        Self::with_arc(Arc::new(Mutex::new(buffer)))
    }

    pub fn with_arc(buffer: Arc<Mutex<PieceTable>>) -> Self {
        Self {
            buffer,
            cursor_line: 0,
            cursor_col: 0,
            desired_col: None,
            mode: EditorMode::Normal,
            keymap: TableKeymap::new(),
            shared_register: Arc::default(),
            clipboard: None,
            viewport_scroll: 0,
            viewport_height: 24,
            viewport_width: 80,
            h_scroll: 0,
            visual_anchor: None,
            last_visual_lines: None,
            search_pattern: String::new(),
            search_direction_forward: true,
            incsearch_origin: None,
            ex_completer: ExCompleter::new(),
            last_find: None,
            last_command: None,
            status: String::new(),
            options: EditorOptions::default(),
            highlight: None,
            ephemeral: EphemeralHighlights::new(),
            marks: HashMap::new(),
            pending_block_insert: None,
        }
    }
}

// --- Utility methods ---
impl Editor {
    pub fn buf(&self) -> MutexGuard<'_, PieceTable> {
        self.buffer.lock().unwrap_or_else(|p| p.into_inner())
    }

    /// Replace buffer content entirely (external reload). Resets cursor to top.
    pub fn replace_content(&mut self, content: &str) {
        *self.buf() = PieceTable::from_text(content);
        self.cursor_line = 0;
        self.cursor_col = 0;
        self.viewport_scroll = 0;
        self.h_scroll = 0;
    }
}
