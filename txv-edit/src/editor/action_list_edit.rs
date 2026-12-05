//! Editor actions that change text, modes and selections.

use super::action_list_motion::mark;
use super::action_table::ActionDef;
use super::action_table::ActionKind::{CharArg, Plain};
use super::command::Command;

/// Editing, undo, registers, modes, visual operations, completion.
pub const EDIT_ACTIONS: &[ActionDef] = &[
    ("insert-newline", "Break the line", Plain(|| Command::InsertNewline)),
    ("insert-tab", "Insert a tab", Plain(|| Command::InsertChar('\t'))),
    (
        "delete-char",
        "Delete the character under the cursor",
        Plain(|| Command::DeleteCharForward),
    ),
    (
        "delete-char-back",
        "Delete the character before the cursor",
        Plain(|| Command::DeleteCharBackward),
    ),
    ("delete-line", "Delete the line", Plain(|| Command::DeleteLine)),
    ("delete-word", "Delete to the next word", Plain(|| Command::DeleteWord)),
    (
        "delete-word-back",
        "Delete to the previous word",
        Plain(|| Command::DeleteWordBackward),
    ),
    (
        "delete-to-end",
        "Delete to the line end",
        Plain(|| Command::DeleteToEnd),
    ),
    (
        "delete-to-start",
        "Delete to the line start",
        Plain(|| Command::DeleteToStart),
    ),
    ("change-word", "Change to the word end", Plain(|| Command::ChangeWord)),
    ("change-line", "Change the line", Plain(|| Command::ChangeLine)),
    (
        "change-to-end",
        "Change to the line end",
        Plain(|| Command::ChangeToEnd),
    ),
    ("substitute", "Change the character", Plain(|| Command::Substitute)),
    ("substitute-line", "Change the line", Plain(|| Command::SubstituteLine)),
    ("join-lines", "Join the next line", Plain(|| Command::JoinLines)),
    (
        "toggle-case",
        "Toggle the character's case",
        Plain(|| Command::ToggleCase),
    ),
    (
        "replace-char",
        "Replace the character with CHAR",
        CharArg(Command::ReplaceChar),
    ),
    ("indent", "Indent the line", Plain(|| Command::Indent)),
    ("unindent", "Unindent the line", Plain(|| Command::Unindent)),
    (
        "operator-delete",
        "Delete (operator)",
        Plain(|| Command::OperatorDelete),
    ),
    (
        "operator-change",
        "Change (operator)",
        Plain(|| Command::OperatorChange),
    ),
    ("operator-yank", "Yank (operator)", Plain(|| Command::OperatorYank)),
    ("undo", "Undo", Plain(|| Command::Undo)),
    ("redo", "Redo", Plain(|| Command::Redo)),
    ("yank-line", "Yank the line", Plain(|| Command::YankLine)),
    ("yank-word", "Yank the word", Plain(|| Command::YankWord)),
    ("yank-to-end", "Yank to the line end", Plain(|| Command::YankToEnd)),
    ("paste", "Paste after", Plain(|| Command::Paste)),
    ("paste-before", "Paste before", Plain(|| Command::PasteBefore)),
    ("insert", "Insert before the cursor", Plain(|| Command::EnterInsertMode)),
    ("replace-mode", "Replace mode", Plain(|| Command::EnterReplaceMode)),
    ("append", "Insert after the cursor", Plain(|| Command::EnterInsertAfter)),
    (
        "append-line-end",
        "Insert at the line end",
        Plain(|| Command::EnterInsertLineEnd),
    ),
    (
        "insert-line-start",
        "Insert at the line start",
        Plain(|| Command::EnterInsertLineStart),
    ),
    ("open-below", "Open a line below", Plain(|| Command::EnterInsertBelow)),
    ("open-above", "Open a line above", Plain(|| Command::EnterInsertAbove)),
    ("leave-insert", "Back to normal mode", Plain(|| Command::ExitInsertMode)),
    ("visual", "Select characters", Plain(|| Command::EnterVisual)),
    ("visual-line", "Select lines", Plain(|| Command::EnterVisualLine)),
    ("visual-block", "Select a block", Plain(|| Command::EnterVisualBlock)),
    ("leave-visual", "End the selection", Plain(|| Command::ExitVisual)),
    ("visual-delete", "Delete the selection", Plain(|| Command::VisualDelete)),
    ("visual-yank", "Yank the selection", Plain(|| Command::VisualYank)),
    ("visual-change", "Change the selection", Plain(|| Command::VisualChange)),
    (
        "visual-indent",
        "Indent the selected lines",
        Plain(|| Command::VisualIndent),
    ),
    (
        "visual-unindent",
        "Unindent the selected lines",
        Plain(|| Command::VisualUnindent),
    ),
    (
        "visual-command",
        "An ex command on the selection",
        Plain(|| Command::VisualExCommand),
    ),
    (
        "block-insert",
        "Insert before the block",
        Plain(|| Command::BlockInsert),
    ),
    ("block-append", "Append after the block", Plain(|| Command::BlockAppend)),
    (
        "block-replace",
        "Replace the block with CHAR",
        CharArg(Command::BlockReplace),
    ),
    ("command-line", "An ex command (:)", Plain(|| Command::EnterCommandMode)),
    (
        "goto-definition",
        "Go to the definition (LSP)",
        Plain(|| Command::GotoDefinition),
    ),
    ("dot-repeat", "Repeat the last change", Plain(|| Command::DotRepeat)),
    (
        "set-mark",
        "Set mark CHAR (a-z, A-Z)",
        CharArg(|c| mark(c, Command::SetMark)),
    ),
    (
        "jump-mark",
        "Jump to mark CHAR",
        CharArg(|c| mark(c, Command::JumpToMark)),
    ),
    ("completion-next", "Next completion", Plain(|| Command::CompletionNext)),
    (
        "completion-prev",
        "Previous completion",
        Plain(|| Command::CompletionPrev),
    ),
];
