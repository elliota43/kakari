use crossterm::style::{Color, ResetColor, SetBackgroundColor, SetForegroundColor};
use crossterm::terminal::{Clear, ClearType};
use crossterm::{cursor, queue};
use crossterm::{execute, style, terminal};
use std::io::{Result, Write, stdout};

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

    pub fn cursor_position(&self, x: u16, y: u16) -> Result<()> {
        queue!(stdout(), cursor::MoveTo(x, y))
    }

    pub fn cursor_hide(&self) -> Result<()> {
        queue!(stdout(), cursor::Hide)
    }

    pub fn cursor_show(&self) -> Result<()> {
        queue!(stdout(), cursor::Show)
    }

    pub fn flush(&self) -> Result<()> {
        stdout().flush()
    }

    pub fn clear_line(&self) -> Result<()> {
        queue!(stdout(), Clear(ClearType::CurrentLine))
    }

    pub fn print(&self, s: &str) -> Result<()> {
        queue!(stdout(), style::Print(s))
    }

    pub fn set_bg_color(&self, color: Color) -> Result<()> {
        queue!(stdout(), SetBackgroundColor(color))
    }

    pub fn set_fg_color(&self, color: Color) -> Result<()> {
        queue!(stdout(), SetForegroundColor(color))
    }

    pub fn reset_color(&self) -> Result<()> {
        queue!(stdout(), ResetColor)
    }
}

impl Drop for Terminal {
    fn drop(&mut self) {
        crossterm::terminal::disable_raw_mode().unwrap();
    }
}
