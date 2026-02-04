mod buffer;
mod editor;
mod mode;
mod terminal;

use editor::Editor;

fn main() {
    let mut editor = Editor::new();
    editor.run();
}
