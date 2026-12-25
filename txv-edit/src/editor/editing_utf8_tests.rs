// Marker for mcp-lint: #[cfg(test)]
//! Backspace over characters wider than one byte (`◒`, `₁`, `…`): the
//! cursor column counts characters, the buffer offsets bytes.

use txv_core::event::{KeyCode, KeyEvent, KeyMod};

use super::keymap::Keymap;
use super::Editor;

fn key(ed: &mut Editor, code: KeyCode) {
    let key = KeyEvent::new(code, KeyMod::default());
    let mode = ed.mode();
    let cmd = ed.keymap_mut().handle_key(&key, mode);
    ed.execute(cmd);
}

fn type_text(ed: &mut Editor, text: &str) {
    for ch in text.chars() {
        key(ed, KeyCode::Char(ch));
    }
}

fn first_line(ed: &mut Editor) -> String {
    ed.buf().line(0).unwrap_or_default()
}

#[test]
fn backspace_removes_whole_multibyte_characters() {
    let mut ed = Editor::from_text("grea");
    type_text(&mut ed, "A");
    type_text(&mut ed, "|x ◒₁ …|");
    assert_eq!(first_line(&mut ed), "grea|x ◒₁ …|");
    for _ in 0..4 {
        key(&mut ed, KeyCode::Backspace);
    }
    assert_eq!(first_line(&mut ed), "grea|x ◒");
    for _ in 0..4 {
        key(&mut ed, KeyCode::Backspace);
    }
    assert_eq!(first_line(&mut ed), "grea");
}

#[test]
fn backspace_after_leading_spaces_and_a_wide_character() {
    let mut ed = Editor::from_text("    ₁");
    type_text(&mut ed, "A");
    key(&mut ed, KeyCode::Backspace);
    assert_eq!(first_line(&mut ed), "    ");
    key(&mut ed, KeyCode::Backspace);
    assert!(first_line(&mut ed).len() < 4, "soft tab back over plain spaces");
}

#[test]
fn backspace_joins_a_line_after_a_wide_character() {
    let mut ed = Editor::from_text("◒₁\nx");
    type_text(&mut ed, "j0i");
    key(&mut ed, KeyCode::Backspace);
    assert_eq!(first_line(&mut ed), "◒₁x");
}

#[test]
/// Every command at every column of a line of wide characters: none may panic.
fn normal_mode_edits_on_wide_characters_do_not_panic() {
    let text = "a◒₁ …|b\n  ₁◒ x\n…";
    for keys in [
        "x", "lx", "llx", "rZ", "lrZ", "~", "l~", "J", "dw", "lcwZ", "D", "lD", "A", "jx", "jlllx", "p", "P", "yyp",
        "o", "O",
    ] {
        let mut ed = Editor::from_text(text);
        for pos in 0..6 {
            let mut ed2 = Editor::from_text(text);
            for _ in 0..pos {
                key(&mut ed2, KeyCode::Char('l'));
            }
            type_text(&mut ed2, keys);
            key(&mut ed2, KeyCode::Esc);
            assert!(ed2.buf().line_count() >= 1, "{keys} at {pos}");
        }
        type_text(&mut ed, keys);
        key(&mut ed, KeyCode::Backspace);
        key(&mut ed, KeyCode::Esc);
    }
}
