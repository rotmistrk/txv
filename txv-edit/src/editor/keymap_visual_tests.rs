// Marker for mcp-lint: #[cfg(test)]
//! Counts in visual mode: `5j`, `120G`, `3w` move the selection's end;
//! a count never repeats an operator.

use txv_core::event::{KeyCode, KeyEvent, KeyMod};

use super::keymap::EditorMode;
use super::Editor;

/// A changelog of `lines` lines, each with a few words.
fn changelog(lines: usize) -> String {
    (0..lines)
        .map(|i| format!("v{i}.{}: fix paging in list {i} and stop grep from tab {i}", i % 7))
        .collect::<Vec<_>>()
        .join("\n")
}

/// Press `text` one key at a time, executing each command as the view does.
fn press(ed: &mut Editor, text: &str) {
    for ch in text.chars() {
        let key = KeyEvent::new(KeyCode::Char(ch), KeyMod::default());
        let mode = ed.mode();
        let cmd = ed.keymap_mut().handle_key(&key, mode);
        ed.execute(cmd);
    }
}

fn press_esc(ed: &mut Editor) {
    let key = KeyEvent::new(KeyCode::Esc, KeyMod::default());
    let mode = ed.mode();
    let cmd = ed.keymap_mut().handle_key(&key, mode);
    ed.execute(cmd);
}

use super::keymap::Keymap;

fn editor() -> Editor {
    Editor::from_text(&changelog(400))
}

#[test]
fn count_j_moves_the_selection_end_by_that_many_lines() {
    let mut ed = editor();
    press(&mut ed, "10GV");
    assert_eq!(ed.mode(), EditorMode::VisualLine);
    press(&mut ed, "5j");
    assert_eq!(ed.cursor_line(), 14);
    assert_eq!(ed.visual_anchor().map(|a| a.0), Some(9), "the anchor stays");
    press(&mut ed, "12k");
    assert_eq!(ed.cursor_line(), 2);
}

#[test]
fn count_g_goes_to_that_line_and_plain_g_to_the_end() {
    let mut ed = editor();
    press(&mut ed, "V120G");
    assert_eq!(ed.cursor_line(), 119);
    assert_eq!(ed.visual_anchor().map(|a| a.0), Some(0));
    press(&mut ed, "G");
    assert_eq!(ed.cursor_line(), 399);
}

#[test]
fn multi_digit_counts_and_zero_inside_a_count() {
    let mut ed = editor();
    press(&mut ed, "v100j");
    assert_eq!(ed.cursor_line(), 100);
    press(&mut ed, "0");
    assert_eq!(ed.cursor_col(), 0, "0 without a pending count is line start");
}

#[test]
fn count_w_moves_words() {
    let mut ed = Editor::from_text("one two three four five six seven");
    press(&mut ed, "v3w");
    assert_eq!(ed.cursor_col(), 14, "at 'four'");
}

#[test]
fn a_count_before_an_operator_is_dropped_not_repeated() {
    let mut ed = editor();
    let before = ed.buf().line_count();
    press(&mut ed, "V2j3d");
    assert_eq!(ed.buf().line_count(), before - 3, "the three selected lines went once");
    assert_eq!(ed.mode(), EditorMode::Normal);
    // The stray count did not stay behind to multiply the next motion.
    press(&mut ed, "j");
    assert_eq!(ed.cursor_line(), 1);
}

#[test]
fn escape_clears_a_pending_count() {
    let mut ed = editor();
    press(&mut ed, "v4");
    press_esc(&mut ed);
    press(&mut ed, "j");
    assert_eq!(ed.cursor_line(), 1, "4 was forgotten");
}

#[test]
fn normal_mode_counts_still_work() {
    let mut ed = editor();
    press(&mut ed, "5j");
    assert_eq!(ed.cursor_line(), 5);
    press(&mut ed, "100G");
    assert_eq!(ed.cursor_line(), 99);
}
