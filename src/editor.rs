use crossterm::{
    event::{self, Event, KeyCode, KeyEvent, KeyModifiers},
    terminal::{disable_raw_mode, enable_raw_mode},
};

pub struct Editor {}

impl Editor {
    pub fn default() -> Self {
        Editor {}
    }

    pub fn run(&self) {
        enable_raw_mode().unwrap();

        loop {
            if event::poll(std::time::Duration::from_millis(100)).unwrap() {
                match event::read().unwrap() {
                    Event::Key(KeyEvent {
                        code, modifiers, ..
                    }) => match code {
                        KeyCode::Char('q') => break,
                        KeyCode::Char('c') if modifiers.contains(KeyModifiers::CONTROL) => break,
                        KeyCode::Esc => break,
                        KeyCode::Char(c) => {
                            println!("Char: {c:?}\r");
                        }
                        KeyCode::Up => println!("Up Arrow\r"),
                        KeyCode::Down => println!("Down Arrow\r"),
                        KeyCode::Left => println!("Left Arrow!\r"),
                        KeyCode::Right => println!("Right Arrow!\r"),
                        KeyCode::Enter => println!("Enter!\r"),
                        KeyCode::Backspace => println!("Backspace!\r"),
                        _ => println!("Other key: {code:?}\r"),
                    },
                    Event::Resize(cols, rows) => {
                        println!("Resized to {cols}x{rows}\r");
                    }
                    Event::Mouse(mouse_event) => {
                        println!("Mouse: {mouse_event:?}\r");
                    }
                    _ => {}
                }
            }
        }
        disable_raw_mode().unwrap();
    }
}
