use unicode_segmentation::UnicodeSegmentation;

use crate::editor::{
    cursor::{ChildIdx, Cursor, CursorControl},
    event::{self, CharInsertOptions},
};

use super::*;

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
                let ChildIdx::Item {
                    child_idx,
                    text_idx,
                } = cursor.child_index()
                else {
                    return;
                };

                if let Some(new_cursor) = self.as_ref().move_left(cursor.clone()) {
                    *cursor = new_cursor
                }

                let remove_child = match self.get_child_mut(child_idx).unwrap() {
                    ChildMut::Atom(atom) => match atom {
                        Atom::Text(text) => {
                            let (end_idx, s) = text
                                .grapheme_indices(true)
                                .nth(text_idx.idx().expect("A text child should mean a text_idx"))
                                .unwrap();

                            text.drain(end_idx..end_idx + s.len());
                            text.is_empty()
                        }
                        Atom::Operator(_) => true,
                    },
                    ChildMut::Container(Container {
                        kind:
                            ContainerKind::SubScript { sequence }
                            | ContainerKind::SuperScript { sequence },
                        ..
                    }) => {
                        let id = *sequence;

                        self.tree()
                            .get_sequence(id)
                            .expect("Sequence should exist")
                            .child_count()
                            == 0
                    }
                    ChildMut::Container(Container {
                        kind: ContainerKind::Fraction { .. },
                        ..
                    }) => false,
                };

                if remove_child {
                    match self.children.remove(child_idx) {
                        Child::Atom(_) => {}
                        Child::Container(container_id) => {
                            let _ = self.tree.delete_container(container_id).unwrap();
                        }
                    }
                }

                let _ = join_text_children(&mut self.children, child_idx);
            }
            event::Event::Insert(insert_item) => {
                insert_item::handle(self, insert_item, char_insertion_options, cursor)
            }
            event::Event::Delete => {
                let Some(next_cursor) = self.as_ref().move_right(cursor.clone()) else {
                    return;
                };

                if next_cursor.sequence_id() != self.id() {
                    *cursor = next_cursor;
                    return;
                }

                let context = self.text_around_cursor(cursor.child_index());

                let Some(remove_idx) = (match context {
                    text::CursorTextMut::MutText {
                        child_idx,
                        cursor_idx,
                        text,
                    } => {
                        if let Some((cursor_idx, g)) = text.grapheme_indices(true).nth(cursor_idx) {
                            text.drain(cursor_idx..cursor_idx + g.len());

                            text.is_empty().then_some(child_idx)
                        } else {
                            Some(child_idx)
                        }
                    }
                    text::CursorTextMut::NoText { child_idx } => Some(child_idx),
                }) else {
                    return;
                };

                self.children.remove(remove_idx);
            }
        }
    }
}
