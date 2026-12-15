//! The background colour reported to programs that ask for it (`OSC 11;?`).

use txv_core::cell::Color;

use super::TermBuf;

impl TermBuf {
    /// Report `color` when a program asks for the background. Only true-colour
    /// values can be reported; anything else turns the answer off.
    pub fn set_background_color(&mut self, color: Color) {
        let rgb = match color {
            Color::Rgb(r, g, b) => Some((r, g, b)),
            _ => None,
        };
        self.set_background_report(rgb);
    }
}
