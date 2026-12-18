use std::cmp::min;

use crate::editor::cursor::CursorPos;
use crate::tree::{Atom, ChildRef, SequenceRef};

use super::super::{Cursor, CursorControl};

impl CursorControl for SequenceRef<'_> {
    fn move_left(&self, mut cursor: Cursor) -> Option<Cursor> {
        if self.id() != cursor.sequence_id {
            return None;
        }

        let Some(new_idx) = cursor.child_index.checked_sub(1) else {
            return self.parent()?.move_left(cursor);
        };

        let new_idx = min(new_idx, self.child_count());

        if let Some(ChildRef::Container(container_ref)) = self.get_child(new_idx) {
            if let Some(highlight) = cursor.highlight.as_mut() {
                if let Some(sequence) = highlight.try_descend(container_ref.id()) {
                    return Some(
                        cursor.with_pos(
                            self.tree()
                                .get_sequence(sequence)
                                .expect("PLEASE WORK")
                                .rightmost_cursor(),
                        ),
                    );
                }
            } else {
                return Some(cursor.with_pos(container_ref.rightmost_cursor()));
            }
        }

        Some(cursor.with_index(new_idx))
    }

    fn move_right(&self, mut cursor: Cursor) -> Option<Cursor> {
        if self.id() != cursor.sequence_id {
            return None;
        }

        let child_count = self.child_count();

        let current_idx = cursor.child_index;

        if current_idx >= child_count {
            return Some(cursor.with_pos(self.parent()?.leftmost_cursor()));
        };

        if let Some(ChildRef::Container(container_ref)) = self.get_child(current_idx) {
            if let Some(highlight) = cursor.highlight.as_mut() {
                if let Some(sequence) = highlight.try_descend(container_ref.id()) {
                    return Some(
                        cursor.with_pos(
                            self.tree()
                                .get_sequence(sequence)
                                .expect("PLEASE WORK")
                                .leftmost_cursor(),
                        ),
                    );
                }
            } else {
                return Some(cursor.with_pos(container_ref.leftmost_cursor()));
            }
        }

        // Cannot panic as already checked the len is less than a number that must fit in a `usize`
        // Also must be <= `child_count`
        Some(cursor.with_index(current_idx + 1))
    }

    fn jump_left(&self, cursor: Cursor) -> Option<Cursor> {
        if self.id() != cursor.sequence_id {
            return None;
        };

        if cursor.child_index == 0 {
            return self.parent()?.move_left(cursor);
        };

        let new_idx = if matches!(
            self.get_child(cursor.child_index),
            Some(ChildRef::Atom(Atom::Char(_)))
        ) {
            let mut iter = self.children().into_iter();

            let _ = iter.nth_back(self.child_count() - cursor.child_index);

            iter.rposition(|child| !matches!(child, ChildRef::Atom(Atom::Char(_))))
                .map_or(0, |i| {
                    if i.saturating_add(1) == cursor.child_index {
                        i
                    } else {
                        i.saturating_add(1)
                    }
                })
        } else {
            cursor.child_index - 1
        };

        let new_idx = min(new_idx, self.child_count());

        Some(cursor.with_index(new_idx))
    }

    fn jump_right(&self, cursor: Cursor) -> Option<Cursor> {
        if self.id() != cursor.sequence_id {
            return None;
        }

        let child_count = self.child_count();

        if cursor.child_index >= child_count {
            return Some(cursor.with_pos(self.parent()?.leftmost_cursor()));
        };

        let new_idx = if matches!(
            self.get_child(cursor.child_index),
            Some(ChildRef::Atom(Atom::Char(_)))
        ) {
            let mut iter = self.children().into_iter();

            let _ = iter.nth(cursor.child_index);

            iter.rposition(|child| !matches!(child, ChildRef::Atom(Atom::Char(_))))
                .map_or(child_count, |i| {
                    if i.saturating_sub(1) == cursor.child_index {
                        i
                    } else {
                        i.saturating_sub(1)
                    }
                })
        } else {
            cursor.child_index + 1
        };

        // Cannot panic as already checked the len is less than a number that must fit in a `usize`
        // Also must be <= `child_count`
        Some(cursor.with_index(new_idx))
    }

    fn leftmost_cursor(&self) -> CursorPos {
        CursorPos {
            sequence_id: self.id(),
            child_index: 0,
        }
    }

    fn rightmost_cursor(&self) -> CursorPos {
        CursorPos {
            sequence_id: self.id(),
            child_index: self.child_count(),
        }
    }
}
