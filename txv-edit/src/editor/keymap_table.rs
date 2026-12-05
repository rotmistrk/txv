//! `TableKeymap` — keys to editor commands through binding tables.
//!
//! The tables come from an `EditorKeySource` (the built-in vi layout, or an
//! application's live bindings) and are asked on every key. Built in, as in
//! vi: a count before a command (`12j`), and `"x` naming a register.

use std::mem;
use std::sync::Arc;

use txv_core::event::{KeyCode, KeyEvent};

use super::action_table::{find_action, ActionKind};
use super::command::Command;
use super::default_key_source::DefaultEditorKeys;
use super::key_source::{EditorKeyClass, EditorKeySource, EditorLookup};
use super::keymap::{EditorMode, Keymap};

/// The editor's keymap.
#[derive(Debug)]
pub struct TableKeymap {
    source: Arc<dyn EditorKeySource>,
    /// Keys of a sequence typed so far (`d` of `dw`).
    keys: Vec<KeyEvent>,
    /// An action waiting for its character (`f` of `fx`).
    char_arg: Option<fn(char) -> Command>,
    /// `"` was typed: the next character names the register.
    register_prefix: bool,
    pub(super) pending_count: Option<usize>,
    /// The register named by `"x`, until a yank or paste uses it.
    pub(super) pending_register: Option<char>,
}

impl Default for TableKeymap {
    fn default() -> Self {
        Self::new()
    }
}

impl TableKeymap {
    /// The built-in vi layout.
    pub fn new() -> Self {
        Self::with_source(Arc::new(DefaultEditorKeys))
    }

    pub fn with_source(source: Arc<dyn EditorKeySource>) -> Self {
        Self {
            source,
            keys: Vec::new(),
            char_arg: None,
            register_prefix: false,
            pending_count: None,
            pending_register: None,
        }
    }

    /// Take keys from `source` from now on (an application's bindings).
    pub fn set_source(&mut self, source: Arc<dyn EditorKeySource>) {
        self.source = source;
    }

    /// True while a multi-key command is half typed (`d`, `g`, `f`, `"x`).
    pub fn has_pending_key(&self) -> bool {
        !self.keys.is_empty() || self.char_arg.is_some() || self.register_prefix || self.pending_register.is_some()
    }

    /// The count typed so far (`12` of `12j`), without using it up.
    pub fn peek_count(&self) -> Option<usize> {
        self.pending_count
    }

    pub fn count(&mut self) -> usize {
        self.pending_count.take().unwrap_or(1)
    }

    /// Digits before a command are its count (`0` only after another digit).
    fn try_count(&mut self, key: &KeyEvent) -> bool {
        let KeyCode::Char(c @ '0'..='9') = key.code() else {
            return false;
        };
        if (c == '0' && self.pending_count.is_none()) || key.modifiers().ctrl() || key.modifiers().alt() {
            return false;
        }
        let digit = (c as usize) - ('0' as usize);
        self.pending_count = Some(self.pending_count.unwrap_or(0) * 10 + digit);
        true
    }

    /// `"x`: name the register for the next yank or paste.
    fn try_register(&mut self, key: &KeyEvent) -> bool {
        if self.register_prefix {
            self.register_prefix = false;
            if let KeyCode::Char(reg) = key.code() {
                self.pending_register = Some(reg);
            }
            return true;
        }
        let quote = key.code() == KeyCode::Char('"') && !key.modifiers().ctrl() && !key.modifiers().alt();
        self.register_prefix = quote;
        quote
    }

    /// The character an action waits for (`x` of `fx`).
    fn take_char_arg(&mut self, key: &KeyEvent) -> Option<Command> {
        let make = self.char_arg.take()?;
        match key.code() {
            KeyCode::Char(c) => Some(make(c)),
            _ => {
                self.pending_count = None;
                Some(Command::Noop)
            }
        }
    }

    /// Feed `key` to the sequence and look it up in `class`.
    fn sequence_key(&mut self, class: EditorKeyClass, key: &KeyEvent) -> Command {
        self.keys.push(*key);
        let found = self.source.lookup(class, &self.keys);
        if found == EditorLookup::Prefix {
            return Command::Noop;
        }
        let typed = mem::take(&mut self.keys).len();
        match found {
            EditorLookup::Action(name) => self.action_command(&name),
            EditorLookup::App(token) => {
                self.pending_count = None;
                Command::AppKey(token)
            }
            _ => self.unbound(class, key, typed),
        }
    }

    fn action_command(&mut self, name: &str) -> Command {
        match find_action(name) {
            Some(ActionKind::Plain(make)) => make(),
            Some(ActionKind::CharArg(make)) => {
                self.char_arg = Some(make);
                Command::Noop
            }
            Some(ActionKind::LineOr(make)) => match self.pending_count.take() {
                Some(n) => Command::GotoLine(n),
                None => make(),
            },
            None => Command::Noop,
        }
    }

    /// Unbound: typed in insert mode; a broken sequence drops the count.
    fn unbound(&mut self, class: EditorKeyClass, key: &KeyEvent, typed: usize) -> Command {
        if typed > 1 {
            self.pending_count = None;
            return Command::Noop;
        }
        match key.code() {
            KeyCode::Char(c) if class == EditorKeyClass::Insert && !key.modifiers().ctrl() => Command::InsertChar(c),
            _ => Command::Noop,
        }
    }

    fn normal_key(&mut self, key: &KeyEvent) -> Command {
        if let Some(cmd) = self.take_char_arg(key) {
            return cmd;
        }
        if self.keys.is_empty() && (self.try_register(key) || self.try_count(key)) {
            return Command::Noop;
        }
        self.sequence_key(EditorKeyClass::Normal, key)
    }

    fn insert_key(&mut self, key: &KeyEvent) -> Command {
        if let Some(cmd) = self.take_char_arg(key) {
            return cmd;
        }
        self.sequence_key(EditorKeyClass::Insert, key)
    }

    /// A count only repeats motions in visual mode: `5j` and `120G` move
    /// the selection's end, but `3d` must not delete three times.
    fn visual_key(&mut self, key: &KeyEvent) -> Command {
        if let Some(cmd) = self.take_char_arg(key) {
            return cmd;
        }
        if self.keys.is_empty() && self.try_count(key) {
            return Command::Noop;
        }
        let cmd = self.sequence_key(EditorKeyClass::Visual, key);
        if cmd != Command::Noop && !cmd.is_motion() {
            self.pending_count = None;
        }
        cmd
    }
}

impl Keymap for TableKeymap {
    fn handle_key(&mut self, key: &KeyEvent, mode: EditorMode) -> Command {
        let cmd = match mode {
            EditorMode::Normal => self.normal_key(key),
            EditorMode::Insert | EditorMode::Replace => self.insert_key(key),
            EditorMode::Visual | EditorMode::VisualLine | EditorMode::VisualBlock => self.visual_key(key),
            EditorMode::Command | EditorMode::Search => Command::Noop,
        };
        if cmd != Command::Noop {
            if let Some(n) = self.pending_count.take() {
                return Command::Repeat(n, Box::new(cmd));
            }
        }
        cmd
    }

    fn mode_label(&self, mode: EditorMode) -> &str {
        match mode {
            EditorMode::Normal => "NORMAL",
            EditorMode::Insert => "INSERT",
            EditorMode::Replace => "REPLACE",
            EditorMode::Visual => "VISUAL",
            EditorMode::VisualLine => "V-LINE",
            EditorMode::VisualBlock => "V-BLOCK",
            EditorMode::Command => "COMMAND",
            EditorMode::Search => "SEARCH",
        }
    }
}
