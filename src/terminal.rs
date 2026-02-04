use crossterm::cursor;
use crossterm::terminal::{Clear, ClearType};
use crossterm::{execute, terminal};
use std::io::Result;
pub struct Terminal {}

impl Terminal {
    pub fn new() -> Self {
        if let Err(e) = crossterm::terminal::enable_raw_mode() {
            eprintln!("Error entering raw mode: {e}");
            std::process::exit(1);
        }

        Self {}
    }

    pub fn size(&self) -> (u16, u16) {
        terminal::size().expect("Failed to get terminal size")
    }

    pub fn clear(&self) -> Result<()> {
        execute!(
            std::io::stdout(),
            Clear(ClearType::All),
            cursor::MoveTo(0, 0),
        )
    }
}

impl Drop for Terminal {
    fn drop(&mut self) {
        crossterm::terminal::disable_raw_mode().unwrap();
    }
}
