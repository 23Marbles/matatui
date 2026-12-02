use crate::editor::cursor::{ChildIdx, TextIdx};
use crate::tree::{Atom, ChildRef, SequenceRef};

use super::super::{Cursor, CursorControl};
use super::text_grapheme_count;

impl CursorControl for SequenceRef<'_> {
    fn move_left(&self, mut cursor: Cursor) -> Option<Cursor> {
        if self.id() != cursor.sequence_id {
            return None;
        }

        let mut move_cursor_to_prev_child = false;

        match &mut cursor.child_index {
            ChildIdx::Item {
                text_idx: TextIdx::Idx(0),
                ..
            } => move_cursor_to_prev_child = true,
            ChildIdx::Item {
                text_idx: TextIdx::Idx(text_idx),
                ..
            } => *text_idx -= 1,
            ChildIdx::Item {
                child_idx,
                text_idx: TextIdx::None,
            } => match self.get_child(*child_idx).unwrap() {
                ChildRef::Atom(_) => move_cursor_to_prev_child = true,
                ChildRef::Container(container_ref) => cursor = container_ref.rightmost_cursor(),
            },
            ChildIdx::Start => {
                let parent = self.parent()?;
                cursor = parent.move_left(cursor)?;
            }
        };

        if move_cursor_to_prev_child && cursor.child_index.idx() == Some(0) {
            return Some(Cursor {
                child_index: ChildIdx::Start,
                ..cursor
            });
        }

        if let Some(ChildIdx::Item {
            child_idx,
            text_idx,
        }) = move_cursor_to_prev_child.then_some(&mut cursor.child_index)
        {
            *child_idx -= 1;

            *text_idx = get_text_end_idx(self.get_child(*child_idx).unwrap());
        }

        Some(cursor)
    }

    fn move_right(&self, mut cursor: Cursor) -> Option<Cursor> {
        if self.id() != cursor.sequence_id {
            return None;
        }

        let is_last_idx = match (self.child_count(), cursor.child_index.idx()) {
            (0, _) => true,
            (count, Some(idx)) if count - 1 == idx => true,
            _ => false,
        };

        let move_onto_next_child = if let Some((ChildRef::Atom(Atom::Text(text)), text_idx)) =
            match cursor.child_index {
                ChildIdx::Item {
                    child_idx,
                    text_idx: TextIdx::Idx(ref mut text_idx),
                } if let Some(child) = self.get_child(child_idx) => Some((child, text_idx)),
                _ => None,
            } {
            if text_grapheme_count(text)
                .checked_sub(1)
                .is_none_or(|last_idx| last_idx == *text_idx)
            {
                true
            } else {
                *text_idx += 1;
                false
            }
        } else {
            true
        };

        match (move_onto_next_child, is_last_idx) {
            (true, true) => self.parent()?.move_right(cursor),
            (true, false) => {
                let next_idx = cursor
                    .child_index
                    .idx()
                    .map_or(0, |current_idx| current_idx + 1);
                let next_child = self.get_child(next_idx).unwrap();

                match next_child {
                    ChildRef::Atom(atom) => Some(Cursor {
                        child_index: ChildIdx::Item {
                            child_idx: next_idx,
                            text_idx: match atom {
                                Atom::Text(_) => TextIdx::Idx(0),
                                Atom::Operator(_) => TextIdx::None,
                            },
                        },
                        ..cursor
                    }),
                    ChildRef::Container(container_ref) => Some(container_ref.leftmost_cursor()),
                }
            }
            (false, _) => Some(cursor),
        }
    }

    fn jump_left(&self, cursor: Cursor) -> Option<Cursor> {
        if self.id() != cursor.sequence_id {
            return None;
        };

        match cursor.child_index {
            ChildIdx::Item { child_idx: 0, .. } => Some(Cursor {
                child_index: ChildIdx::Start,
                ..cursor
            }),
            ChildIdx::Item { child_idx, .. } => {
                let new_child_idx = child_idx - 1;

                Some(Cursor {
                    child_index: ChildIdx::Item {
                        child_idx: new_child_idx,
                        text_idx: if let Some(child) = self.get_child(new_child_idx) {
                            get_text_end_idx(child)
                        } else {
                            TextIdx::None
                        },
                    },
                    ..cursor
                })
            }
            ChildIdx::Start => {
                let parent = self.parent()?;
                parent.jump_left(cursor)
            }
        }
    }

    fn jump_right(&self, cursor: Cursor) -> Option<Cursor> {
        if self.id() != cursor.sequence_id {
            return None;
        };

        let child_count = self.child_count();

        let new_idx = match cursor.child_index {
            ChildIdx::Start => 0,
            ChildIdx::Item {
                child_idx,
                text_idx,
            } => {
                if let Some(TextIdx::Idx(text_end_idx)) = self
                    .get_child(child_idx)
                    .map(|child| get_text_end_idx(child))
                    && text_idx < text_end_idx
                {
                    return Some(Cursor {
                        child_index: ChildIdx::Item {
                            child_idx,
                            text_idx: TextIdx::Idx(text_end_idx),
                        },
                        ..cursor
                    });
                } else {
                    child_idx + 1
                }
            }
        };

        if new_idx >= child_count {
            return self.parent()?.jump_right(cursor);
        }

        Some(Cursor {
            child_index: ChildIdx::Item {
                child_idx: new_idx,
                text_idx: get_text_end_idx(self.get_child(new_idx).expect("Already checked len")),
            },
            ..cursor
        })
    }

    fn leftmost_cursor(&self) -> Cursor {
        Cursor {
            sequence_id: self.id(),
            child_index: ChildIdx::Start,
            highlight: None,
        }
    }

    fn rightmost_cursor(&self) -> Cursor {
        let child = self
            .child_count()
            .checked_sub(1)
            .map(|idx| (self.get_child(idx).unwrap(), idx));

        Cursor {
            sequence_id: self.id(),
            child_index: child
                .map(|(child, idx)| ChildIdx::Item {
                    child_idx: idx,
                    text_idx: get_text_end_idx(child),
                })
                .unwrap_or(ChildIdx::Start),
            highlight: None,
        }
    }
}

fn get_text_end_idx(child: ChildRef<'_>) -> TextIdx {
    if let ChildRef::Atom(Atom::Text(text)) = child
        && let Some(text_len) = text_grapheme_count(text).checked_sub(1)
    {
        TextIdx::Idx(text_len)
    } else {
        TextIdx::None
    }
}
