use crate::terminal::Terminal;
use crossterm::event::{self, Event, KeyCode, KeyEvent};
use std::io::Result;

pub struct Editor {
    terminal: Terminal,
    should_quit: bool,
    terminal_size: (u16, u16),
    cursor_x: u16,
    cursor_y: u16,
}

impl Editor {
    pub fn new() -> Self {
        let terminal = Terminal::new();
        let terminal_size = terminal.size();

        Editor {
            terminal,
            terminal_size,
            should_quit: false,
            cursor_x: 0,
            cursor_y: 0,
        }
    }

    pub fn run(&mut self) {
        self.terminal.clear().unwrap();

        loop {
            if let Err(e) = self.refresh_screen() {
                self.die(&e);
            }

            if let Err(e) = self.process_keypress() {
                self.die(&e);
            }

            if self.should_quit {
                break;
            }
        }
    }

    fn refresh_screen(&mut self) -> Result<()> {
        self.terminal.cursor_hide()?;
        self.terminal.cursor_position(0, 0)?;
        self.draw_rows()?;
        self.terminal
            .cursor_position(self.cursor_x, self.cursor_y)?;
        self.terminal.cursor_show()?;
        self.terminal.flush()?;
        Ok(())
    }

    fn process_keypress(&mut self) -> Result<()> {
        let event = event::read()?;

        if let Event::Key(KeyEvent { code, .. }) = event {
            match code {
                KeyCode::Char('q') => {
                    self.should_quit = true;
                }
                KeyCode::Left => {
                    self.cursor_x = self.cursor_x.saturating_sub(1);
                }
                KeyCode::Right => {
                    if self.cursor_x < self.terminal_size.0 - 1 {
                        self.cursor_x += 1;
                    }
                }
                KeyCode::Down => {
                    if self.cursor_y < self.terminal_size.1 - 1 {
                        self.cursor_y += 1;
                    }
                }
                KeyCode::Up => {
                    self.cursor_y = self.cursor_y.saturating_sub(1);
                }
                _ => {}
            }
        }

        Ok(())
    }

    fn draw_rows(&mut self) -> Result<()> {
        let height = self.terminal_size.1;

        for row in 0..height {
            self.terminal.cursor_position(0, row)?;
            self.terminal.print("~")?;
        }

        Ok(())
    }

    fn die(&self, e: &std::io::Error) {
        self.terminal.clear().unwrap();
        eprintln!("{e}");
        std::process::exit(1);
    }
}
