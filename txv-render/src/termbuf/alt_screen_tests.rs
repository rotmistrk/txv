// Marker for mcp-lint: #[cfg(test)]
//! The alternate screen, driven by the escapes full-screen programs send.

use super::TermBuf;

const COLS: u16 = 40;
const ROWS: u16 = 10;

fn shell_with_history(lines: usize) -> TermBuf {
    let mut t = TermBuf::with_scrollback(COLS, ROWS, 500);
    for i in 0..lines {
        t.process(format!("$ build step {i:03}\r\n").as_bytes());
    }
    t.process(b"$ vim notes.md");
    t
}

fn grid(t: &TermBuf) -> Vec<String> {
    (0..t.grid_rows() as usize)
        .map(|y| {
            t.grid_line(y)
                .map(|l| l.iter().map(|c| c.ch).collect::<String>())
                .unwrap_or_default()
                .trim_end()
                .to_string()
        })
        .collect()
}

/// What an editor draws on its screen: a full page and a status line.
fn draw_editor(t: &mut TermBuf) {
    t.process(b"\x1b[H\x1b[2J");
    for i in 0..(ROWS - 1) {
        t.process(format!("~ editor line {i}\r\n").as_bytes());
    }
    t.process(b"-- INSERT --");
}

#[test]
fn entering_shows_a_blank_screen_and_leaving_brings_the_shell_back() {
    let mut t = shell_with_history(30);
    let before = grid(&t);
    let cursor = t.cursor();
    t.process(b"\x1b[?1049h");
    assert!(t.alt_screen_active());
    assert!(grid(&t).iter().all(String::is_empty), "blank: {:?}", grid(&t));
    draw_editor(&mut t);
    assert!(grid(&t).iter().any(|l| l.contains("editor line 3")));
    t.process(b"\x1b[?1049l");
    assert!(!t.alt_screen_active());
    assert_eq!(grid(&t), before, "the shell screen is back as it was");
    assert_eq!(t.cursor(), cursor, "and the cursor too");
}

#[test]
fn nothing_the_program_scrolls_goes_to_the_scrollback() {
    let mut t = shell_with_history(30);
    let kept = t.scrollback_len();
    t.process(b"\x1b[?1049h");
    for i in 0..200 {
        t.process(format!("pager line {i}\r\n").as_bytes());
    }
    assert_eq!(t.scrollback_len(), kept, "the pager's lines are not history");
    t.process(b"\x1b[?1049l");
    for offset in 0..t.scrollback_len() {
        let line: String = t
            .scrollback_line(offset)
            .map(|l| l.iter().map(|c| c.ch).collect())
            .unwrap_or_default();
        assert!(!line.contains("pager"), "{line}");
    }
}

#[test]
fn the_switch_applies_to_the_rest_of_the_same_output() {
    let mut t = shell_with_history(5);
    t.process(b"\x1b[?1049h\x1b[Hinside\x1b[?1049lafter");
    assert!(!grid(&t).iter().any(|l| l.contains("inside")), "{:?}", grid(&t));
    assert!(
        grid(&t).iter().any(|l| l.ends_with("$ vim notes.mdafter")),
        "{:?}",
        grid(&t)
    );
}

#[test]
fn modes_47_and_1047_switch_too_and_leave_the_cursor_where_the_program_put_it() {
    for mode in [47, 1047] {
        let mut t = shell_with_history(5);
        let before = grid(&t);
        t.process(format!("\x1b[?{mode}h\x1b[3;7Hx").as_bytes());
        assert!(t.alt_screen_active(), "mode {mode}");
        t.process(format!("\x1b[?{mode}l").as_bytes());
        assert_eq!(grid(&t), before, "mode {mode}: shell screen back");
        assert_eq!(t.cursor(), (7, 2), "mode {mode}: cursor not restored");
    }
}

#[test]
fn a_second_enter_or_a_stray_leave_changes_nothing() {
    let mut t = shell_with_history(5);
    let before = grid(&t);
    t.process(b"\x1b[?1049l");
    assert_eq!(grid(&t), before, "leave without enter");
    t.process(b"\x1b[?1049h");
    draw_editor(&mut t);
    t.process(b"\x1b[?1049h");
    assert!(
        grid(&t).iter().any(|l| l.contains("-- INSERT --")),
        "a second enter keeps the program's screen"
    );
    t.process(b"\x1b[?1049l");
    assert_eq!(grid(&t), before);
}

#[test]
fn resizing_while_on_keeps_both_screens() {
    let mut t = shell_with_history(30);
    t.process(b"\x1b[?1049h");
    draw_editor(&mut t);
    t.resize_simple(60, 14);
    assert_eq!(t.grid_rows(), 14);
    assert!(t.alt_screen_active());
    assert!(
        grid(&t).iter().any(|l| l.contains("editor line 2")),
        "alt kept: {:?}",
        grid(&t)
    );
    t.process(b"\x1b[?1049l");
    assert_eq!(t.grid_rows(), 14);
    let all = grid(&t).join("\n");
    assert!(all.contains("build step"), "main screen back at the new size:\n{all}");
    assert!(!all.contains("editor line"), "no editor lines in the shell:\n{all}");
}

#[test]
fn with_the_alt_screen_disabled_the_program_draws_on_the_main_screen() {
    let mut t = shell_with_history(5);
    t.set_alt_screen_enabled(false);
    t.process(b"\x1b[?1049h");
    assert!(!t.alt_screen_active());
    draw_editor(&mut t);
    t.process(b"\x1b[?1049l");
    assert!(
        grid(&t).iter().any(|l| l.contains("editor line")),
        "as before: drawn over the shell"
    );
}
