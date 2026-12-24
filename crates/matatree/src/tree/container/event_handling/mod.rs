pub(crate) mod deletion;

use crate::editor::{cursor::Cursor, event};

use super::*;

impl ContainerMut<'_> {
    pub fn handle_event(self, event: event::Event, cursor: &mut Cursor) -> Option<event::Event> {
        match event {
            event::Event::MoveCursorLogical { .. } => {
                unimplemented!("Should be handled by the editor")
            }
            event::Event::Backspace if cursor.highlight.is_none() => {
                deletion::handle_backspace(self, cursor)
            }
            event::Event::Delete if cursor.highlight.is_none() => {
                deletion::handle_delete(self, cursor)
            }
            event => Some(event),
        }
    }
}
