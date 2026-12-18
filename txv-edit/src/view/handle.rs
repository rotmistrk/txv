//! handle() implementation for EditorView.

use txv_core::prelude::*;

use super::{EditorView, CM_EDITOR_CLOSE, CM_EDITOR_CONTENT_CHANGED, CM_EDITOR_CURSOR_MOVED, CM_EDITOR_SAVE};
use crate::editor::command::Command;
use crate::editor::keymap::Keymap;
use crate::editor::motions::word_at;
use crate::editor::EditorAction;
use crate::view::delegate::EditorViewDelegate;
use crate::view::key_state::KeyState;

impl<D: EditorViewDelegate> EditorView<D> {
    pub(super) fn handle_impl(&mut self, event: &Event) -> HandleResult {
        let from_line = self.editor.cursor_line();
        if self.cmdline_active {
            let r = self.handle_cmdline_event(event);
            self.settle_after(from_line);
            self.flush_delegate();
            return r;
        }
        let result = match event {
            Event::Tick => {
                self.tick_count += 1;
                self.delegate.on_tick(&mut self.editor, self.tick_count)
            }
            Event::Command { id, data, .. } => self.delegate.on_command(*id, data, &mut self.editor),
            Event::Paste(text) => {
                let r = self.delegate.on_paste(text, &mut self.editor);
                if r == HandleResult::Ignored {
                    self.handle_paste(text)
                } else {
                    r
                }
            }
            Event::Key(key) => self.handle_key(*key),
            _ => HandleResult::Ignored,
        };
        self.settle_after(from_line);
        self.flush_delegate();
        result
    }

    /// Let the delegate move the cursor again when a key moved it off `from_line`.
    fn settle_after(&mut self, from_line: usize) {
        if self.editor.cursor_line() == from_line {
            return;
        }
        if self.delegate.settle_cursor(&mut self.editor, from_line) {
            self.ensure_cursor_visible();
            self.group.mark_dirty();
            self.delegate.on_cursor_moved(&self.editor);
        }
    }

    fn flush_delegate(&mut self) {
        for (id, data) in self.delegate.drain_commands() {
            self.group.put_command(id, data);
        }
        for (id, data) in self.delegate.drain_broadcasts() {
            self.group.put_broadcast(id, data);
        }
        if self.delegate.needs_redraw(&self.editor) {
            self.group.mark_dirty();
        }
    }

    fn handle_key(&mut self, key: KeyEvent) -> HandleResult {
        let before = KeyState::of(&self.editor);
        let pre = self.delegate.on_key_pre(&key, &mut self.editor);
        self.report_delegate_changes(&before);
        if let Some(result) = pre {
            return result;
        }
        let old_mode = self.editor.mode();
        let old_line = self.editor.cursor_line();
        let old_col = self.editor.cursor_col();

        let cmd = self.editor.keymap_mut().handle_key(&key, old_mode);
        if cmd == Command::Noop {
            return HandleResult::Consumed;
        }
        if let Some(r) = self.check_mode_entry(&cmd) {
            return r;
        }

        let is_search = Self::is_search_command(&cmd);
        let action = self.editor.execute(cmd);
        self.process_action(&action);
        self.ensure_cursor_visible();
        if !is_search || !self.editor.options().hlsearch() {
            self.editor.set_highlight(None);
        }

        self.delegate.on_action_post(&action, &self.editor);
        let new_mode = self.editor.mode();
        if new_mode != old_mode {
            self.delegate.on_mode_changed(old_mode, new_mode, &self.editor);
        }
        if self.editor.cursor_line() != old_line || self.editor.cursor_col() != old_col {
            self.delegate.on_cursor_moved(&self.editor);
        }

        self.group.mark_dirty();
        HandleResult::Consumed
    }

    /// A delegate that handles a key itself may edit the text or move the
    /// cursor. Tell the rest of the app what the editor would have told it:
    /// the text changed (autosave, language server), the cursor moved, the
    /// mode changed; and keep the cursor on screen.
    fn report_delegate_changes(&mut self, before: &KeyState) {
        let after = KeyState::of(&self.editor);
        if after == *before {
            return;
        }
        if after.revision != before.revision {
            let changed = EditorAction::ContentChanged;
            self.process_action(&changed);
            self.delegate.on_action_post(&changed, &self.editor);
        }
        self.ensure_cursor_visible();
        if after.mode != before.mode {
            self.delegate.on_mode_changed(before.mode, after.mode, &self.editor);
        }
        if (after.line, after.col) != (before.line, before.col) {
            self.delegate.on_cursor_moved(&self.editor);
        }
        self.group.mark_dirty();
    }

    fn is_search_command(cmd: &Command) -> bool {
        matches!(
            cmd,
            Command::SearchNext
                | Command::SearchPrev
                | Command::SearchWordForward
                | Command::SearchWordBackward
                | Command::SearchForward(_)
                | Command::SearchBackward(_)
        )
    }

    fn check_mode_entry(&mut self, cmd: &Command) -> Option<HandleResult> {
        if *cmd == Command::EnterCommandMode {
            self.activate_cmdline(":");
            return Some(HandleResult::Consumed);
        }
        if *cmd == Command::VisualExCommand {
            self.editor.save_visual_range();
            self.activate_cmdline_with_text(":", "'<,'>");
            return Some(HandleResult::Consumed);
        }
        if *cmd == Command::EnterSearchMode {
            self.editor.incsearch_origin = Some((self.editor.cursor_line(), self.editor.cursor_col()));
            self.editor.search_direction_forward = true;
            self.activate_cmdline("/");
            return Some(HandleResult::Consumed);
        }
        if *cmd == Command::EnterSearchBackward {
            self.editor.incsearch_origin = Some((self.editor.cursor_line(), self.editor.cursor_col()));
            self.editor.search_direction_forward = false;
            self.activate_cmdline("?");
            return Some(HandleResult::Consumed);
        }
        if *cmd == Command::LspRename {
            let word =
                word_at(&self.editor.buf(), self.editor.cursor_line(), self.editor.cursor_col()).unwrap_or_default();
            self.activate_cmdline_with_text(":", &format!("lsp-rename {word}"));
            return Some(HandleResult::Consumed);
        }
        None
    }

    pub(super) fn process_action(&mut self, action: &EditorAction) {
        if self.delegate.on_action(action) {
            return;
        }
        match action {
            EditorAction::SaveRequested => {
                self.group.put_command(CM_EDITOR_SAVE, None);
            }
            EditorAction::CloseRequested | EditorAction::ForceCloseRequested => {
                self.group.put_command(CM_EDITOR_CLOSE, None);
            }
            EditorAction::CursorMoved => {
                self.group.put_command(CM_EDITOR_CURSOR_MOVED, None);
            }
            EditorAction::ContentChanged => {
                self.hl_cache.invalidate_from(self.editor.cursor_line());
                self.group.put_command(CM_EDITOR_CONTENT_CHANGED, None);
            }
            _ => {}
        }
    }
}
