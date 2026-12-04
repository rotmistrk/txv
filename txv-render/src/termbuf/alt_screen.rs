//! The alternate screen: full-screen programs (vim, less, htop) switch to
//! it and back. While it is on, the main screen's rows and cursor wait in
//! a MainScreen, nothing goes to the scrollback, and the main screen comes
//! back unchanged when the program leaves.

use super::row::Row;
use super::screen_switch::ScreenSwitch;
use super::TermBuf;

/// The main screen, put aside while the alternate screen is shown.
pub(super) struct MainScreen {
    cells: Vec<Row>,
    cursor: (u16, u16),
    scroll_region: (u16, u16),
}

impl TermBuf {
    /// True while a program shows the alternate screen.
    pub fn alt_screen_active(&self) -> bool {
        self.main_screen.is_some()
    }

    /// Whether programs may switch to the alternate screen. Off: the switch
    /// is ignored and they draw on the main screen.
    pub fn set_alt_screen_enabled(&mut self, enabled: bool) {
        self.alt_screen_enabled = enabled;
    }

    pub(super) fn apply_screen_switch(&mut self, switch: ScreenSwitch) {
        if !self.alt_screen_enabled {
            return;
        }
        match switch {
            ScreenSwitch::Enter => self.enter_alt_screen(),
            ScreenSwitch::Leave { restore_cursor } => self.leave_alt_screen(restore_cursor),
        }
    }

    fn enter_alt_screen(&mut self) {
        if self.main_screen.is_some() {
            return;
        }
        let blank = (0..self.rows).map(|_| Row::new(self.cols as usize)).collect();
        let cells = std::mem::replace(&mut self.cells, blank);
        self.main_screen = Some(MainScreen {
            cells,
            cursor: (self.cursor_x, self.cursor_y),
            scroll_region: (self.scroll_top, self.scroll_bottom),
        });
        self.scroll_top = 0;
        self.scroll_bottom = self.rows.saturating_sub(1);
    }

    fn leave_alt_screen(&mut self, restore_cursor: bool) {
        let Some(main) = self.main_screen.take() else {
            return;
        };
        self.cells = main.cells;
        (self.scroll_top, self.scroll_bottom) = main.scroll_region;
        // 1049 restores the cursor of the moment the program switched;
        // 47/1047 leave it where the program put it.
        if restore_cursor {
            (self.cursor_x, self.cursor_y) = main.cursor;
        }
        self.clamp_cursor();
    }

    /// Resize with the alternate screen on: the main screen is resized as
    /// usual (`resize_main` reflows it with the scrollback), the alternate
    /// one is cut or padded (the program redraws it).
    pub(super) fn resize_with_alt(&mut self, cols: u16, rows: u16, resize_main: fn(&mut TermBuf, u16, u16)) {
        let Some(main) = self.main_screen.take() else {
            resize_main(self, cols, rows);
            return;
        };
        let alt = std::mem::replace(&mut self.cells, main.cells);
        let alt_cursor = (self.cursor_x, self.cursor_y);
        (self.cursor_x, self.cursor_y) = main.cursor;
        resize_main(self, cols, rows);
        let resized_main = std::mem::replace(&mut self.cells, fit(alt, cols, rows));
        self.main_screen = Some(MainScreen {
            cells: resized_main,
            cursor: (self.cursor_x, self.cursor_y),
            scroll_region: (0, rows.saturating_sub(1)),
        });
        (self.cursor_x, self.cursor_y) = alt_cursor;
        self.clamp_cursor();
    }

    fn clamp_cursor(&mut self) {
        self.cursor_x = self.cursor_x.min(self.cols.saturating_sub(1));
        self.cursor_y = self.cursor_y.min(self.rows.saturating_sub(1));
    }
}

/// `rows` cut or padded to `cols` x `height`.
fn fit(mut rows: Vec<Row>, cols: u16, height: u16) -> Vec<Row> {
    rows.truncate(height as usize);
    for row in &mut rows {
        row.cells.resize(cols as usize, Default::default());
        row.wrapped = false;
    }
    while rows.len() < height as usize {
        rows.push(Row::new(cols as usize));
    }
    rows
}
