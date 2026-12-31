use std::io::stdout;

use crossterm::{
    event::{KeyboardEnhancementFlags, PopKeyboardEnhancementFlags, PushKeyboardEnhancementFlags},
    execute,
};
use matatree::editor::{CursoredTree, Editor};
use matatree_tui::RatatuiEditor;
use ratatui::crossterm::event::{self, Event, KeyCode, KeyEvent, KeyModifiers};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut editor = RatatuiEditor::from_tree(CursoredTree::default());

    let mut stdout = stdout();

    execute!(
        stdout,
        PushKeyboardEnhancementFlags(KeyboardEnhancementFlags::DISAMBIGUATE_ESCAPE_CODES)
    )?;

    let res = ratatui::run(|terminal| {
        loop {
            terminal.draw(|frame| {
                frame.render_widget(
                    &editor,
                    frame.area().centered(
                        ratatui::layout::Constraint::Percentage(50),
                        ratatui::layout::Constraint::Percentage(80),
                    ),
                )
            })?;
            let event = event::read()?;

            match event {
                Event::Key(KeyEvent {
                    code: KeyCode::Esc, ..
                }) => {
                    break Ok(());
                }
                Event::Key(KeyEvent {
                    code: KeyCode::Right,
                    modifiers,
                    kind,
                    ..
                }) if modifiers.intersects(KeyModifiers::ALT) && !kind.is_release() => {
                    editor.move_right();
                }
                Event::Key(KeyEvent {
                    code: KeyCode::Left,
                    modifiers,
                    kind,
                    ..
                }) if modifiers.intersects(KeyModifiers::ALT) && !kind.is_release() => {
                    editor.move_left();
                }
                Event::Key(KeyEvent {
                    code: KeyCode::Up,
                    modifiers,
                    kind,
                    ..
                }) if modifiers.intersects(KeyModifiers::ALT) && !kind.is_release() => {
                    editor.move_up();
                }
                Event::Key(KeyEvent {
                    code: KeyCode::Down,
                    modifiers,
                    kind,
                    ..
                }) if modifiers.intersects(KeyModifiers::ALT) && !kind.is_release() => {
                    editor.move_down();
                }
                event => editor.handle_event(event),
            };
        }
    });

    execute!(stdout, PopKeyboardEnhancementFlags)?;

    res
}
