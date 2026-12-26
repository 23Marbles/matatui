pub(crate) mod brackets;
pub(crate) mod deletion;

use crate::{
    editor::{cursor::Cursor, event},
    tree::event_handling::brackets::{insert_bracket_end, insert_bracket_start},
};

use super::*;

impl ContainerMut<'_> {
    pub fn handle_event(self, event: event::Event, cursor: &mut Cursor) -> Option<event::Event> {
        match (event, self.kind()) {
            (event::Event::MoveCursorLogical { .. }, _) => {
                unimplemented!("Should be handled by the editor")
            }
            (event::Event::Backspace, _) if cursor.highlight.is_none() => {
                deletion::handle_backspace(self, cursor)
            }
            (event::Event::Delete, _) if cursor.highlight.is_none() => {
                deletion::handle_delete(self, cursor)
            }
            (
                event::Event::Insert(event::InsertItem::Char(')')),
                ContainerKind::Brackets {
                    bracket_type: Brackets::PartialBracketsStart,
                    sequence,
                },
            ) if cursor.sequence_id() == *sequence => {
                let mut container = self;

                insert_bracket_end(&mut container, cursor);

                None
            }
            (
                event::Event::Insert(event::InsertItem::Char('(')),
                ContainerKind::Brackets {
                    bracket_type: Brackets::PartialBracketsEnd,
                    sequence,
                },
            ) if cursor.sequence_id() == *sequence => {
                let mut container = self;

                insert_bracket_start(&mut container, cursor);

                None
            }
            (event, _) => Some(event),
        }
    }
}
