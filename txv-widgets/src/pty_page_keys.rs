//! PageKeys — what PgUp/PgDn do in a terminal outside scroll mode.

/// Where PgUp/PgDn go while the terminal is not in scroll mode.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PageKeys {
    /// They scroll the terminal's history (any other key returns to live).
    #[default]
    Scroll,
    /// They go to the program, like any other key.
    App,
}
