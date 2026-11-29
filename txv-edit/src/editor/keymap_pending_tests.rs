// Marker for mcp-lint: #[cfg(test)]
//! What a delegate can see of a half-typed command before the keymap
//! consumes the next key.

use txv_core::event::{KeyCode, KeyEvent, KeyMod};

use super::keymap::Keymap;
use super::Editor;

fn press(ed: &mut Editor, text: &str) {
    for ch in text.chars() {
        let key = KeyEvent::new(KeyCode::Char(ch), KeyMod::default());
        let mode = ed.mode();
        let cmd = ed.keymap_mut().handle_key(&key, mode);
        ed.execute(cmd);
    }
}

fn notes() -> Editor {
    let text: Vec<String> = (0..40).map(|i| format!("line {i}: rotate the keys")).collect();
    Editor::from_text(&text.join("\n"))
}

#[test]
fn an_operator_is_pending_until_its_motion_arrives() {
    let mut ed = notes();
    assert!(!ed.keymap().has_pending_key());
    press(&mut ed, "d");
    assert!(ed.keymap().has_pending_key());
    press(&mut ed, "w");
    assert!(!ed.keymap().has_pending_key());
}

#[test]
fn a_register_prefix_is_pending() {
    let mut ed = notes();
    press(&mut ed, "\"");
    assert!(ed.keymap().has_pending_key());
}

#[test]
fn a_count_is_visible_and_not_used_up_by_peeking() {
    let mut ed = notes();
    assert_eq!(ed.keymap().peek_count(), None);
    press(&mut ed, "12");
    assert_eq!(ed.keymap().peek_count(), Some(12));
    assert_eq!(ed.keymap().peek_count(), Some(12));
    assert_eq!(ed.keymap_mut().count(), 12);
    assert_eq!(ed.keymap().peek_count(), None);
}

#[test]
fn place_cursor_forgets_the_column_vertical_moves_aimed_for() {
    let mut ed = notes();
    ed.set_cursor_col(15);
    press(&mut ed, "j");
    ed.place_cursor(5, 3);
    press(&mut ed, "j");
    assert_eq!((ed.cursor_line(), ed.cursor_col()), (6, 3));
}

#[test]
fn place_cursor_stays_inside_the_text() {
    let mut ed = notes();
    ed.place_cursor(2, 500);
    assert_eq!(ed.cursor_col(), "line 2: rotate the keys".len() - 1);
    ed.place_cursor(900, 0);
    assert_eq!(ed.cursor_line(), 39);
}
