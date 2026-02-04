use crate::terminal::Terminal;
use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyModifiers};

use std::io::Result;

pub struct Editor {
    terminal: Terminal,
    should_quit: bool,
}

impl Editor {
    pub fn new() -> Self {
        Editor {
            terminal: Terminal::new(),
            should_quit: false,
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

    fn refresh_screen(&self) -> Result<()> {
        self.terminal.clear()?;
        Ok(())
    }

    fn process_keypress(&mut self) -> Result<()> {
        let event = event::read()?;

        if let Event::Key(KeyEvent { code, .. }) = event {
            match code {
                KeyCode::Char('q') => {
                    self.should_quit = true;
                }
                _ => {}
            }
        }

        Ok(())
    }

    fn die(&self, e: &std::io::Error) {
        self.terminal.clear().unwrap();
        eprintln!("{e}");
        std::process::exit(1);
    }
}
