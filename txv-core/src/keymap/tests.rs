// Marker for mcp-lint: #[cfg(test)]
use super::*;
use crate::event::{KeyCode, KeyEvent, KeyMod};

fn ctrl(c: char) -> KeyEvent {
    KeyEvent::new(KeyCode::Char(c), KeyMod::CTRL)
}

fn plain(c: char) -> KeyEvent {
    KeyEvent::new(KeyCode::Char(c), KeyMod::NONE)
}

fn seq(spec: &str) -> KeySeq {
    match KeySeq::parse(spec) {
        Ok(s) => s,
        Err(e) => panic!("{spec}: {e}"),
    }
}

fn parsed(spec: &str) -> KeyEvent {
    match parse_key(spec) {
        Ok(k) => k,
        Err(e) => panic!("{spec}: {e}"),
    }
}

#[test]
fn all_spellings_of_ctrl_x_are_one_key() {
    for spec in [
        "C-x",
        "c-x",
        "Ctrl-x",
        "ctrl-x",
        "CTRL+x",
        "ctrl+x",
        "Control-x",
        "^x",
        "^X",
    ] {
        assert_eq!(parsed(spec), ctrl('x'), "{spec}");
    }
}

#[test]
fn alt_and_shift_spellings() {
    let alt_f = KeyEvent::new(KeyCode::Char('f'), KeyMod::ALT);
    for spec in ["M-f", "m-f", "Alt-f", "alt+f", "Meta-f", "Opt+f"] {
        assert_eq!(parsed(spec), alt_f, "{spec}");
    }
    let c_s_up = KeyEvent::new(KeyCode::Up, KeyMod::CTRL.with_shift());
    for spec in ["C-S-Up", "ctrl+shift+up", "Shift-Ctrl-UP", "s-c-up"] {
        assert_eq!(parsed(spec), c_s_up, "{spec}");
    }
}

#[test]
fn minus_and_plus_are_keys_too() {
    assert_eq!(parsed("-"), plain('-'));
    assert_eq!(parsed("+"), plain('+'));
    assert_eq!(parsed("C--"), ctrl('-'));
    assert_eq!(parsed("ctrl++"), ctrl('+'));
    let c_m_minus = KeyEvent::new(KeyCode::Char('-'), KeyMod::CTRL.with_alt());
    assert_eq!(parsed("Ctrl-Alt--"), c_m_minus);
}

#[test]
fn named_keys_any_case() {
    assert_eq!(parsed("pgup").code(), KeyCode::PageUp);
    assert_eq!(parsed("PageDown").code(), KeyCode::PageDown);
    assert_eq!(parsed("ESC").code(), KeyCode::Esc);
    assert_eq!(parsed("return").code(), KeyCode::Enter);
    assert_eq!(parsed("f12").code(), KeyCode::F(12));
    assert_eq!(parsed("Space"), plain(' '));
}

#[test]
fn shift_is_part_of_the_character() {
    assert_eq!(parsed("S-g"), plain('G'));
    assert_eq!(parsed("G"), plain('G'));
    let shifted_event = KeyEvent::new(KeyCode::Char('G'), KeyMod::SHIFT);
    assert_eq!(normalize(shifted_event), plain('G'));
    assert_eq!(parsed("S-Tab").code(), KeyCode::BackTab);
}

#[test]
fn bad_keys_are_errors() {
    for spec in ["", "Ctrl-", "Hyper-x", "PgSideways", "F99", "C-ab"] {
        assert!(parse_key(spec).is_err(), "{spec} should be refused");
    }
}

#[test]
fn printing_uses_one_spelling() {
    assert_eq!(format_key(&parsed("ctrl+shift+up")), "C-S-Up");
    assert_eq!(format_key(&parsed("alt+Return")), "M-Enter");
    assert_eq!(seq("ctrl+w  s").to_string(), "C-w s");
    assert_eq!(seq("pgdn").to_string(), "PageDown");
}

#[test]
fn lookup_finds_actions_and_prefixes() {
    let mut table = KeyBindings::new();
    assert_eq!(table.bind(seq("C-q"), "quit"), Ok(None));
    assert_eq!(table.bind(seq("C-w s"), "split"), Ok(None));
    assert_eq!(table.lookup(&[ctrl('q')]), Lookup::Action(&"quit"));
    assert_eq!(table.lookup(&[ctrl('w')]), Lookup::Prefix);
    assert_eq!(table.lookup(&[ctrl('w'), plain('s')]), Lookup::Action(&"split"));
    assert_eq!(table.lookup(&[ctrl('w'), plain('x')]), Lookup::None);
    assert_eq!(table.lookup(&[plain('q')]), Lookup::None);
}

#[test]
fn rebinding_returns_the_old_target() {
    let mut table = KeyBindings::new();
    assert_eq!(table.bind(seq("F1"), "help"), Ok(None));
    assert_eq!(table.bind(seq("f1"), "messages"), Ok(Some("help")));
    assert_eq!(table.len(), 1);
}

#[test]
fn prefix_conflicts_are_refused() {
    let mut table = KeyBindings::new();
    assert_eq!(table.bind(seq("C-w s"), "split"), Ok(None));
    let err = table.bind(seq("C-w"), "close");
    assert!(matches!(err, Err(BindError::PrefixOfBound(_, _))), "{err:?}");
    assert_eq!(table.bind(seq("g"), "top"), Ok(None));
    let err = table.bind(seq("g g"), "top");
    assert!(matches!(err, Err(BindError::ExtendsBound(_, _))), "{err:?}");
}

#[test]
fn unbind_removes_or_reports() {
    let mut table = KeyBindings::new();
    assert_eq!(table.bind(seq("C-d"), "diff"), Ok(None));
    assert_eq!(table.unbind(&seq("ctrl+d")), Ok("diff"));
    assert_eq!(table.lookup(&[ctrl('d')]), Lookup::None);
    assert!(matches!(table.unbind(&seq("C-d")), Err(BindError::NotBound(_))));
}

#[test]
fn pending_runs_a_sequence_across_presses() {
    let mut table = KeyBindings::new();
    assert_eq!(table.bind(seq("C-w v"), "vsplit"), Ok(None));
    let mut pending = KeyPending::new();
    assert_eq!(pending.feed(ctrl('w'), &table), Feed::Pending);
    assert!(pending.is_pending());
    assert_eq!(pending.feed(plain('v'), &table), Feed::Run("vsplit"));
    assert!(!pending.is_pending());
    assert_eq!(pending.feed(ctrl('w'), &table), Feed::Pending);
    assert_eq!(pending.feed(plain('z'), &table), Feed::Unbound(seq("C-w z")));
    assert_eq!(pending.feed(plain('z'), &table), Feed::Unbound(seq("z")));
}

#[test]
fn continuations_and_keys_for_feed_the_help() {
    let mut table = KeyBindings::new();
    for (keys, action) in [
        ("C-w s", "split"),
        ("C-w v", "vsplit"),
        ("F1", "help"),
        ("S-F1", "help"),
    ] {
        assert_eq!(table.bind(seq(keys), action), Ok(None));
    }
    let next: Vec<String> = table
        .continuations(&[ctrl('w')])
        .iter()
        .map(|(s, _)| s.to_string())
        .collect();
    assert_eq!(next, ["C-w s", "C-w v"]);
    let help: Vec<String> = table.keys_for(|t| *t == "help").iter().map(|s| s.to_string()).collect();
    assert_eq!(help, ["F1", "S-F1"]);
}
