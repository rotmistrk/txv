// Marker for mcp-lint: #[cfg(test)]
//! Scroll mode: a toggle that holds the history still, with arrows,
//! PgUp/PgDn and Home/End moving through it. Checked on the drawn screen.

use txv_core::prelude::*;
use txv_render::termbuf::TermBuf;

use crate::pty_page_keys::PageKeys;
use crate::pty_scroll_mode::ScrollMode;
use crate::pty_terminal::PtyTerminal;

const COLS: u16 = 60;
const ROWS: u16 = 20;

pub(crate) fn terminal(cursor_area: u16, scrollback: usize) -> PtyTerminal {
    let mut term = PtyTerminal {
        state: ViewState::default(),
        termbuf: TermBuf::with_scrollback(COLS, ROWS, scrollback),
        session: None,
        base_title: "kiro".to_string(),
        title: "kiro".to_string(),
        osc_suffix: String::new(),
        prev_cols: COLS,
        prev_rows: ROWS,
        exited: true,
        scroll_offset: 0,
        had_output: false,
        pinned_mode: false,
        pinned_bottom_hist: 0,
        cursor_area_lines: cursor_area,
        scroll_mode: ScrollMode::default(),
        signals: Default::default(),
    };
    term.state.set_bounds(Rect::new(0, 0, COLS, ROWS));
    term
}

/// Output lines `from..to` as a build log would print them.
pub(crate) fn output(term: &mut PtyTerminal, from: usize, to: usize) {
    for i in from..to {
        let line = format!("step {i:04}: compiling crate-{} ok\r\n", i % 17);
        let before = term.termbuf.scrollback_len() + term.termbuf.scrollback_evicted();
        term.termbuf.process(line.as_bytes());
        let after = term.termbuf.scrollback_len() + term.termbuf.scrollback_evicted();
        term.scroll_mode_output(after - before);
    }
}

pub(crate) fn press(term: &mut PtyTerminal, code: KeyCode) -> HandleResult {
    term.handle_key(&KeyEvent::new(code, KeyMod::default()))
}

fn screen(term: &mut PtyTerminal) -> Vec<String> {
    term.draw();
    let buf = term.state.buffer_mut();
    (0..buf.height())
        .map(|y| {
            (0..buf.width())
                .map(|x| buf.cell(x, y).ch())
                .collect::<String>()
                .trim_end()
                .to_string()
        })
        .collect()
}

/// The step numbers shown on screen, top to bottom.
pub(crate) fn steps(term: &mut PtyTerminal) -> Vec<usize> {
    screen(term)
        .iter()
        .filter_map(|l| {
            l.strip_prefix("step ")
                .and_then(|s| s.get(..4))
                .and_then(|n| n.parse().ok())
        })
        .collect()
}

#[test]
fn the_toggle_turns_scroll_mode_on_and_off() {
    let mut term = terminal(3, 500);
    output(&mut term, 0, 200);
    assert!(!term.in_scroll_mode());
    term.toggle_scroll_mode();
    assert!(term.in_scroll_mode());
    term.toggle_scroll_mode();
    assert!(!term.in_scroll_mode());
    assert_eq!(steps(&mut term).last(), Some(&199), "live again");
}

#[test]
fn up_and_down_move_one_line_and_page_keys_a_page() {
    let mut term = terminal(0, 500);
    output(&mut term, 0, 200);
    term.toggle_scroll_mode();
    let live = steps(&mut term);
    press(&mut term, KeyCode::Up);
    let one = steps(&mut term);
    assert_eq!(one[0] + 1, live[0], "one line back: {one:?}");
    press(&mut term, KeyCode::PageUp);
    let page = steps(&mut term);
    assert_eq!(
        one[0] - page[0],
        (ROWS - 1) as usize,
        "a page is the pane less one line"
    );
    press(&mut term, KeyCode::Down);
    assert_eq!(steps(&mut term)[0], page[0] + 1);
    press(&mut term, KeyCode::PageDown);
    assert_eq!(steps(&mut term)[0], one[0] + 1);
}

#[test]
fn home_goes_to_the_oldest_line_and_end_to_the_newest() {
    let mut term = terminal(0, 500);
    output(&mut term, 0, 200);
    term.toggle_scroll_mode();
    press(&mut term, KeyCode::Home);
    assert_eq!(steps(&mut term)[0], 0, "the oldest kept line");
    assert_eq!(term.scroll_position().0, term.scroll_position().1, "all the way back");
    press(&mut term, KeyCode::End);
    assert_eq!(steps(&mut term).last(), Some(&199));
    assert!(term.in_scroll_mode(), "End stays in scroll mode");
}

#[test]
fn escape_leaves_scroll_mode_and_shows_the_live_screen() {
    let mut term = terminal(3, 500);
    output(&mut term, 0, 200);
    term.toggle_scroll_mode();
    press(&mut term, KeyCode::PageUp);
    press(&mut term, KeyCode::Esc);
    assert!(!term.in_scroll_mode());
    assert_eq!(steps(&mut term).last(), Some(&199));
}

#[test]
fn in_the_split_view_typing_keeps_scroll_mode_and_the_history() {
    let mut term = terminal(3, 500);
    output(&mut term, 0, 200);
    term.toggle_scroll_mode();
    press(&mut term, KeyCode::PageUp);
    press(&mut term, KeyCode::PageUp);
    let before = steps(&mut term);
    press(&mut term, KeyCode::Char('x'));
    press(&mut term, KeyCode::Enter);
    assert!(term.in_scroll_mode(), "typing goes to the program, scroll mode stays");
    assert_eq!(steps(&mut term), before, "the history did not move");
    let shown = screen(&mut term).join("\n");
    assert!(shown.contains(" lines "), "the separator is drawn:\n{shown}");
}

#[test]
fn without_the_split_typing_leaves_scroll_mode() {
    let mut term = terminal(0, 500);
    output(&mut term, 0, 200);
    term.toggle_scroll_mode();
    press(&mut term, KeyCode::PageUp);
    press(&mut term, KeyCode::Char('x'));
    assert!(!term.in_scroll_mode());
    assert_eq!(steps(&mut term).last(), Some(&199), "back at the cursor");
}

#[test]
fn a_pane_too_small_for_the_split_acts_like_the_full_view() {
    let mut term = terminal(30, 500);
    output(&mut term, 0, 200);
    term.toggle_scroll_mode();
    press(&mut term, KeyCode::PageUp);
    press(&mut term, KeyCode::Char('x'));
    assert!(!term.in_scroll_mode(), "cursor area 30 does not fit in 20 rows");
}

#[test]
fn the_history_holds_still_while_output_arrives() {
    for cursor_area in [0, 3] {
        let mut term = terminal(cursor_area, 500);
        output(&mut term, 0, 200);
        term.toggle_scroll_mode();
        press(&mut term, KeyCode::PageUp);
        press(&mut term, KeyCode::PageUp);
        let before = steps(&mut term);
        let top = before[0];
        output(&mut term, 200, 260);
        let after = steps(&mut term);
        assert_eq!(after[0], top, "cursor area {cursor_area}: same top line, got {after:?}");
        if cursor_area > 0 {
            assert_eq!(after.last(), Some(&259), "the live lines show the new tail");
        }
    }
}

#[test]
fn the_history_holds_still_when_the_scrollback_ring_is_full() {
    let mut term = terminal(0, 300);
    output(&mut term, 0, 1000);
    term.toggle_scroll_mode();
    press(&mut term, KeyCode::PageUp);
    let top = steps(&mut term)[0];
    output(&mut term, 1000, 1100);
    assert_eq!(steps(&mut term)[0], top, "still on step {top}");
}

#[test]
fn new_output_is_flagged_until_scroll_mode_ends() {
    let mut term = terminal(3, 500);
    output(&mut term, 0, 100);
    term.toggle_scroll_mode();
    assert!(!term.scroll_has_new_output());
    output(&mut term, 100, 101);
    assert!(term.scroll_has_new_output());
    term.toggle_scroll_mode();
    assert!(!term.scroll_has_new_output());
    term.toggle_scroll_mode();
    assert!(!term.scroll_has_new_output(), "a new scroll mode starts clean");
}

#[test]
fn page_keys_go_to_the_program_in_app_mode_and_scroll_in_scroll_mode() {
    let mut app = terminal(3, 500);
    output(&mut app, 0, 200);
    app.set_page_keys(PageKeys::App);
    press(&mut app, KeyCode::PageUp);
    assert_eq!(app.scroll_position().0, 0, "PgUp went to the program");
    assert!(!app.in_scroll_mode());

    let mut old = terminal(3, 500);
    output(&mut old, 0, 200);
    press(&mut old, KeyCode::PageUp);
    assert!(old.scroll_position().0 > 0, "PgUp scrolls in Scroll mode (the default)");
}

#[test]
fn the_position_counts_lines_back_out_of_lines_kept() {
    let mut term = terminal(0, 500);
    output(&mut term, 0, 200);
    term.toggle_scroll_mode();
    assert_eq!(term.scroll_position().0, 0);
    press(&mut term, KeyCode::Up);
    press(&mut term, KeyCode::Up);
    let (back, kept) = term.scroll_position();
    assert_eq!(back, 2);
    assert_eq!(kept, 200 - ROWS as usize + 1, "lines that left the screen are kept");
}

#[test]
fn page_keys_go_to_a_program_on_the_alt_screen_even_in_scroll_mode_setting() {
    let mut term = terminal(3, 500);
    output(&mut term, 0, 200);
    term.termbuf.process(b"\x1b[?1049h");
    press(&mut term, KeyCode::PageUp);
    assert_eq!(term.scroll_position().0, 0, "the pager got PgUp");
    term.termbuf.process(b"\x1b[?1049l");
    press(&mut term, KeyCode::PageUp);
    assert!(
        term.scroll_position().0 > 0,
        "back on the main screen PgUp scrolls (Scroll mode)"
    );
}
