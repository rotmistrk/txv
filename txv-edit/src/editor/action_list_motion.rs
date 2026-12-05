//! Editor actions that move the cursor, find, search, and jump.

use super::action_table::ActionDef;
use super::action_table::ActionKind::{CharArg, LineOr, Plain};
use super::command::Command;

/// Moving, finding, searching, marks and LSP jumps.
pub const MOTION_ACTIONS: &[ActionDef] = &[
    ("left", "Cursor left", Plain(|| Command::MoveLeft)),
    ("right", "Cursor right", Plain(|| Command::MoveRight)),
    ("up", "Cursor up", Plain(|| Command::MoveUp)),
    ("down", "Cursor down", Plain(|| Command::MoveDown)),
    ("word-forward", "Next word start", Plain(|| Command::MoveWordForward)),
    (
        "word-backward",
        "Previous word start",
        Plain(|| Command::MoveWordBackward),
    ),
    ("word-end", "Word end", Plain(|| Command::MoveWordEnd)),
    ("line-start", "Line start", Plain(|| Command::MoveLineStart)),
    ("line-end", "Line end", Plain(|| Command::MoveLineEnd)),
    (
        "first-non-blank",
        "First non-blank of the line",
        Plain(|| Command::MoveFirstNonBlank),
    ),
    (
        "file-start",
        "First line (with a count: that line)",
        LineOr(|| Command::MoveFileStart),
    ),
    (
        "file-end",
        "Last line (with a count: that line)",
        LineOr(|| Command::MoveFileEnd),
    ),
    ("half-page-up", "Half a page up", Plain(|| Command::HalfPageUp)),
    ("half-page-down", "Half a page down", Plain(|| Command::HalfPageDown)),
    ("page-up", "A page up", Plain(|| Command::PageUp)),
    ("page-down", "A page down", Plain(|| Command::PageDown)),
    ("match-bracket", "The matching bracket", Plain(|| Command::MatchBracket)),
    ("find-char", "To the next CHAR on the line", CharArg(Command::FindChar)),
    (
        "find-char-back",
        "To the previous CHAR on the line",
        CharArg(Command::FindCharBack),
    ),
    (
        "till-char",
        "Before the next CHAR on the line",
        CharArg(Command::TillChar),
    ),
    (
        "till-char-back",
        "After the previous CHAR on the line",
        CharArg(Command::TillCharBack),
    ),
    ("repeat-find", "Repeat the last f/F/t/T", Plain(|| Command::RepeatFind)),
    (
        "repeat-find-reverse",
        "Repeat the last f/F/t/T backward",
        Plain(|| Command::RepeatFindReverse),
    ),
    ("search", "Search forward", Plain(|| Command::EnterSearchMode)),
    (
        "search-backward",
        "Search backward",
        Plain(|| Command::EnterSearchBackward),
    ),
    ("search-next", "Next match", Plain(|| Command::SearchNext)),
    ("search-prev", "Previous match", Plain(|| Command::SearchPrev)),
    (
        "search-word",
        "Search the word forward",
        Plain(|| Command::SearchWordForward),
    ),
    (
        "search-word-backward",
        "Search the word backward",
        Plain(|| Command::SearchWordBackward),
    ),
    ("goto-show", "Show the definition (LSP)", Plain(|| Command::GotoShow)),
    (
        "find-references",
        "Find references (LSP)",
        Plain(|| Command::FindReferences),
    ),
    ("hover", "Hover information (LSP)", Plain(|| Command::Hover)),
    ("rename", "Rename the symbol (LSP)", Plain(|| Command::LspRename)),
];

/// Marks are letters; any other character does nothing.
pub(super) fn mark(c: char, make: fn(char) -> Command) -> Command {
    if c.is_ascii_alphabetic() {
        make(c)
    } else {
        Command::Noop
    }
}
