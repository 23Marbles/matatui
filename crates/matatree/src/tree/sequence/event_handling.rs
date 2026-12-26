use crate::editor::{
    cursor::Cursor,
    event::{self, CharInsertOptions},
};

use super::*;

mod deletion;
mod insert_item;

impl SequenceMut<'_> {
    pub fn handle_event(
        &mut self,
        event: event::Event,
        char_insertion_options: CharInsertOptions,
        cursor: &mut Cursor,
    ) {
        match event {
            event::Event::MoveCursorLogical { .. } => {
                unimplemented!("Should be handled by the editor")
            }
            event::Event::Backspace => {
                deletion::handle_backspace(self, cursor);
            }
            event::Event::Insert(insert_item) => {
                insert_item::handle(self, insert_item, char_insertion_options, cursor);
            }
            event::Event::Delete => {
                deletion::handle_delete(self, cursor);
            }
        }
    }
}
