// Marker for mcp-lint: #[cfg(test)]
//! A tab shows parts the application set apart: index, label (kind and
//! name), the view's title, status and badge. Lookup goes by label.

use txv_core::prelude::*;

use crate::tab_bar::{TabBar, TabBarMode};
use crate::tab_label::TabLabel;

fn row(bar: &TabBar) -> String {
    let w = bar.buffer().width();
    (0..w).map(|x| bar.buffer().cell(x, 0).ch()).collect()
}

fn agent_bar() -> TabBar {
    let mut bar = TabBar::new(TabBarMode::Static);
    bar.add_tab(TabLabel::named("Kiro", "feature"));
    bar.set_title(0, "kiro: Read the todo");
    bar.set_status(0, "working");
    bar
}

#[test]
fn the_parts_are_joined_in_order_with_the_index_first() {
    let sep = glyphs().chrome().label_separator();
    let mut bar = agent_bar();
    let busy = Style::default().with_fg(Color::Ansi(2));
    bar.set_badge_styled(0, Some("◒".to_string()), Some(busy));
    bar.set_bounds(Rect::new(0, 0, 80, 1));
    bar.draw();
    let want = format!("₁Kiro{sep}feature{sep}kiro: Read the todo{sep}working ◒");
    let shown = row(&bar);
    assert!(shown.contains(&want), "{shown:?} lacks {want:?}");
    let col = shown.chars().position(|c| c == '◒').unwrap();
    let cell = bar.buffer().cell(u16::try_from(col).unwrap(), 0);
    assert_eq!(cell.style().fg(), Color::Ansi(2), "the badge keeps its colour");
}

#[test]
fn a_tab_of_a_kind_alone_shows_only_the_kind() {
    let mut bar = TabBar::new(TabBarMode::Static);
    bar.add_tab("Files");
    assert_eq!(bar.text(0).as_deref(), Some("Files"));
}

#[test]
fn the_view_title_is_cut_but_the_status_stays() {
    let sep = glyphs().chrome().label_separator();
    let mut bar = agent_bar();
    bar.set_title(0, "x".repeat(100));
    let text = bar.text(0).unwrap();
    assert!(text.ends_with(&format!("…{sep}working")), "{text}");
    assert!(text.chars().count() < 100);
}

#[test]
fn lookup_goes_by_label_not_by_text() {
    let mut bar = agent_bar();
    bar.add_tab(TabLabel::named("Shell", "0"));
    assert_eq!(bar.find(&TabLabel::named("Shell", "0")), Some(1));
    assert_eq!(bar.find(&TabLabel::named("Kiro", "feature")), Some(0));
    assert_eq!(bar.find(&TabLabel::from("Kiro")), None);
    bar.set_title(0, "Shell");
    assert_eq!(
        bar.find(&TabLabel::named("Kiro", "feature")),
        Some(0),
        "the title is not the label"
    );
}

#[test]
fn a_label_from_text_is_never_split() {
    let label = TabLabel::from("Kiro:feature");
    assert_eq!((label.kind(), label.name()), ("Kiro:feature", None));
    let renamed = TabLabel::named("Kiro", "a").with_name(Some("b"));
    assert_eq!(renamed, TabLabel::named("Kiro", "b"));
}

#[test]
fn a_long_kind_is_cut_too() {
    let mut bar = TabBar::new(TabBarMode::Static);
    bar.add_tab("a".repeat(70));
    let text = bar.text(0).unwrap();
    assert!(text.ends_with('…') && text.chars().count() == 60, "{text}");
}

fn cell_at(bar: &TabBar, text: &str) -> (usize, Style) {
    let shown = row(bar);
    let col = shown
        .chars()
        .collect::<Vec<_>>()
        .windows(text.chars().count())
        .position(|w| w.iter().collect::<String>() == text)
        .unwrap_or_else(|| panic!("{text:?} not in {shown:?}"));
    (col, bar.buffer().cell(u16::try_from(col).unwrap(), 0).style())
}

#[test]
fn the_status_word_takes_its_own_colour() {
    let mut bar = agent_bar();
    let waiting = Style::default().with_fg(Color::Ansi(3));
    bar.set_status_style(0, Some(waiting));
    bar.set_bounds(Rect::new(0, 0, 80, 1));
    bar.draw();
    assert_eq!(cell_at(&bar, "working").1.fg(), Color::Ansi(3));
    assert_ne!(
        cell_at(&bar, "Kiro").1.fg(),
        Color::Ansi(3),
        "the rest keeps the tab's colour"
    );
}

#[test]
fn nothing_pads_a_badge_before_the_next_tab() {
    let mut bar = TabBar::new(TabBarMode::Static);
    bar.add_tab(TabLabel::named("Shell", "0"));
    bar.add_tab(TabLabel::named("Shell", "1"));
    bar.add_tab("Log");
    bar.set_active(0);
    let idle = Style::default().with_fg(Color::Ansi(3));
    bar.set_badge_styled(1, Some("○".to_string()), Some(idle));
    bar.set_bounds(Rect::new(0, 0, 80, 1));
    bar.draw();
    let bare = glyphs().chrome().tab_separator_bare();
    let (col, _) = cell_at(&bar, &format!("○{bare}"));
    assert!(col > 0, "the badge is followed by the separator itself");
}

#[test]
fn an_unnumbered_tab_ends_with_its_badge() {
    let mut bar = TabBar::new(TabBarMode::Lru);
    bar.add_tab(TabLabel::named("Shell", "0"));
    bar.set_active(0);
    bar.set_badge_styled(0, Some("○".to_string()), Some(Style::default()));
    let right = glyphs().chrome().tab_right();
    bar.set_bounds(Rect::new(0, 0, 40, 1));
    bar.draw();
    cell_at(&bar, &format!("○{right}"));
}
