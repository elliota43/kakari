use crate::buffer::Buffer;
use crate::mode::Mode;
use crate::terminal::Terminal;
use crossterm::event::{self, Event, KeyCode, KeyEvent};
use crossterm::style::Color;
use std::io::Result;

pub struct Editor {
    terminal: Terminal,
    should_quit: bool,
    terminal_size: (u16, u16),
    cursor_x: u16,
    cursor_y: u16,
    mode: Mode,
    buffer: Buffer,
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
            mode: Mode::Normal,
            buffer: Buffer::new(),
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
        self.draw_status_bar()?;
        self.terminal
            .cursor_position(self.cursor_x, self.cursor_y)?;
        self.terminal.cursor_show()?;
        self.terminal.flush()?;
        Ok(())
    }

    fn process_keypress(&mut self) -> Result<()> {
        let event = event::read()?;
        if let Event::Key(KeyEvent { code, .. }) = event {
            match self.mode {
                Mode::Normal => self.process_normal_mode(code),
                Mode::Insert => self.process_insert_mode(code),
            }
        }

        Ok(())
    }

    fn process_normal_mode(&mut self, code: KeyCode) {
        match code {
            KeyCode::Char('q') => self.should_quit = true,
            KeyCode::Char('i') => self.mode = Mode::Insert,
            KeyCode::Left
            | KeyCode::Right
            | KeyCode::Up
            | KeyCode::Down
            | KeyCode::Char('h')
            | KeyCode::Char('l')
            | KeyCode::Char('k')
            | KeyCode::Char('j') => self.move_cursor(code),
            _ => {}
        }
    }

    fn process_insert_mode(&mut self, code: KeyCode) {
        match code {
            KeyCode::Esc => self.mode = Mode::Normal,
            KeyCode::Left | KeyCode::Right | KeyCode::Up | KeyCode::Down => {
                self.move_cursor(code);
            }
            KeyCode::Char(c) => {
                self.buffer
                    .insert_char(self.cursor_x as usize, self.cursor_y as usize, c);
                self.cursor_x += 1;
            }
            KeyCode::Backspace => {
                if self.cursor_x > 0 {
                    self.buffer
                        .delete_char(self.cursor_x as usize, self.cursor_y as usize);
                    self.cursor_x -= 1;
                }
            }
            KeyCode::Enter => {
                self.buffer
                    .insert_newline(self.cursor_x as usize, self.cursor_y as usize);
                self.cursor_y += 1;
                self.cursor_x = 0;
            }
            _ => {}
        }
    }

    fn move_cursor(&mut self, code: KeyCode) {
        match code {
            KeyCode::Left | KeyCode::Char('h') => {
                self.cursor_x = self.cursor_x.saturating_sub(1);
            }
            KeyCode::Right | KeyCode::Char('l') => {
                if self.cursor_x < self.terminal_size.0 - 1 {
                    self.cursor_x += 1;
                }
            }
            KeyCode::Up | KeyCode::Char('k') => {
                self.cursor_y = self.cursor_y.saturating_sub(1);
            }
            KeyCode::Down | KeyCode::Char('j') => {
                if self.cursor_y < self.terminal_size.1 - 2 {
                    self.cursor_y += 1;
                }
            }
            _ => {}
        }
    }

    fn draw_rows(&mut self) -> Result<()> {
        let height = self.terminal_size.1 - 1;

        for row in 0..height {
            self.terminal.cursor_position(0, row)?;
            self.terminal.clear_line()?;

            if let Some(line) = self.buffer.line(row as usize) {
                let width = self.terminal_size.0 as usize;
                let truncated = if line.len() > width {
                    &line[..width]
                } else {
                    line
                };
                self.terminal.print(truncated)?;
            } else {
                self.terminal.print("~")?;
            }
        }
        Ok(())
    }

    fn draw_status_bar(&mut self) -> Result<()> {
        let left = format!("-- {:?} --", self.mode);
        let right = format!("{}:{}", self.cursor_y + 1, self.cursor_x + 1);
        let spaces = self.terminal_size.0 as usize - left.len() - right.len();
        let status = format!("{}{:width$}{}", left, "", right, width = spaces);
        self.terminal.cursor_position(0, self.terminal_size.1 - 1)?;
        self.terminal.set_bg_color(Color::White)?;
        self.terminal.set_fg_color(Color::Black)?;
        self.terminal.print(&status)?;
        self.terminal.reset_color()
    }

    fn die(&self, e: &std::io::Error) {
        self.terminal.clear().unwrap();
        eprintln!("{e}");
        std::process::exit(1);
    }
}
