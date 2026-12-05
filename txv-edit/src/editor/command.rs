//! Command — every operation the editor can perform.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    // Cursor movement
    MoveLeft,
    MoveRight,
    MoveUp,
    MoveDown,
    MoveWordForward,
    MoveWordBackward,
    MoveWordEnd,
    MoveLineStart,
    MoveLineEnd,
    MoveFirstNonBlank,
    MoveFileStart,
    MoveFileEnd,
    GotoLine(usize),
    HalfPageUp,
    HalfPageDown,
    PageUp,
    PageDown,
    MatchBracket,

    // Find char on line
    FindChar(char),
    FindCharBack(char),
    TillChar(char),
    TillCharBack(char),
    RepeatFind,
    RepeatFindReverse,

    // Editing
    InsertChar(char),
    InsertNewline,
    DeleteCharForward,
    DeleteCharBackward,
    DeleteLine,
    DeleteWord,
    DeleteWordBackward,
    DeleteToEnd,
    DeleteToStart,
    ChangeWord,
    ChangeLine,
    ChangeToEnd,
    Substitute,
    SubstituteLine,
    NewlineBelow,
    NewlineAbove,
    JoinLines,
    ToggleCase,
    ReplaceChar(char),
    Indent,
    Unindent,

    // Operators (pending motion)
    OperatorDelete,
    OperatorChange,
    OperatorYank,

    // Undo/redo
    Undo,
    Redo,

    // Clipboard
    YankLine,
    YankWord,
    YankToEnd,
    Paste,
    PasteBefore,

    // Mode
    EnterInsertMode,
    EnterReplaceMode,
    EnterInsertAfter,
    EnterInsertLineEnd,
    EnterInsertLineStart,
    EnterInsertBelow,
    EnterInsertAbove,
    ExitInsertMode,
    EnterVisual,
    EnterVisualLine,
    EnterVisualBlock,
    ExitVisual,

    // Visual mode operations
    VisualDelete,
    VisualYank,
    VisualChange,
    VisualIndent,
    VisualUnindent,
    VisualExCommand,
    BlockInsert,
    BlockAppend,
    BlockReplace(char),

    // Search
    SearchForward(String),
    SearchBackward(String),
    SearchNext,
    SearchPrev,
    SearchWordForward,
    SearchWordBackward,
    EnterSearchMode,
    EnterSearchBackward,

    // Ex / command mode
    EnterCommandMode,
    ExCommand(String),

    // File
    Save,
    CloseBuffer,

    // LSP
    GotoDefinition,
    GotoShow,
    FindReferences,
    Hover,
    LspRename,

    // Repeat
    DotRepeat,

    /// Set a named mark at current position.
    SetMark(char),
    /// Jump to a named mark.
    JumpToMark(char),

    /// Repeat a command N times (count prefix).
    Repeat(usize, Box<Command>),

    // Completion
    CompletionNext,
    CompletionPrev,

    /// A key bound to something the application runs (its token, from
    /// `EditorKeySource`); the editor returns it as `EditorAction::AppKey`.
    AppKey(String),

    // No-op
    Noop,
}

impl Command {
    /// True for commands that only move the cursor. A count before one of
    /// these repeats it (`5j`); a count before anything else is dropped in
    /// visual mode, where the first operator ends the selection.
    pub fn is_motion(&self) -> bool {
        matches!(
            self,
            Self::MoveLeft
                | Self::MoveRight
                | Self::MoveUp
                | Self::MoveDown
                | Self::MoveWordForward
                | Self::MoveWordBackward
                | Self::MoveWordEnd
                | Self::MoveLineStart
                | Self::MoveLineEnd
                | Self::MoveFirstNonBlank
                | Self::MoveFileStart
                | Self::MoveFileEnd
                | Self::GotoLine(_)
                | Self::HalfPageDown
                | Self::HalfPageUp
                | Self::PageDown
                | Self::PageUp
                | Self::MatchBracket
                | Self::FindChar(_)
                | Self::FindCharBack(_)
                | Self::TillChar(_)
                | Self::TillCharBack(_)
                | Self::RepeatFind
                | Self::RepeatFindReverse
        )
    }
}
