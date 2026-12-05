use crate::editor::cursor::{ChildIdx, CursorPos, TextIdx};
use crate::tree::{Atom, ChildRef, ContainerKind, ContainerRef};

use super::super::{Cursor, CursorControl};
use super::text_grapheme_count;

/// Only used by SequenceRef<'_>
impl CursorControl for ContainerRef<'_> {
    fn move_left(&self, mut cursor: Cursor) -> Option<Cursor> {
        let child_id = cursor.sequence_id();

        match self.kind() {
            ContainerKind::Fraction {
                numerator,
                denominator,
            } => {
                if let Some(ref mut highlight_path) = cursor.highlight {
                    if numerator == &child_id || denominator == &child_id {
                        highlight_path.ascend_raw(child_id, self.id());
                    } else {
                        return None;
                    }
                } else if numerator != &child_id {
                    if denominator == &child_id {
                        let sequence = self.tree().get_sequence(*numerator).unwrap();

                        return Some(cursor.with_pos(sequence.rightmost_cursor()));
                    } else {
                        return None;
                    }
                }
            }
            ContainerKind::SubScript { sequence } | ContainerKind::SuperScript { sequence } => {
                if sequence != &child_id {
                    return None;
                }
            }
        };

        Some(cursor.with_pos(get_left_of_container(self)))
    }

    fn move_right(&self, mut cursor: Cursor) -> Option<Cursor> {
        let child_id = cursor.sequence_id();

        match self.kind() {
            ContainerKind::Fraction {
                numerator,
                denominator,
            } => {
                if let Some(ref mut highlight_path) = cursor.highlight {
                    if numerator == &child_id || denominator == &child_id {
                        highlight_path.ascend_raw(child_id, self.id());
                    } else {
                        return None;
                    }
                } else if denominator != &child_id {
                    if numerator == &child_id {
                        let sequence = self.tree().get_sequence(*denominator).unwrap();

                        return Some(cursor.with_pos(sequence.leftmost_cursor()));
                    } else if denominator != &child_id {
                        return None;
                    };
                }
            }
            ContainerKind::SubScript { sequence } | ContainerKind::SuperScript { sequence } => {
                if child_id != *sequence {
                    return None;
                }
            }
        };

        Some(cursor.with_pos(get_right_of_container(self)))
    }

    fn jump_left(&self, mut cursor: Cursor) -> Option<Cursor> {
        let child_id = cursor.sequence_id();

        if match self.kind() {
            ContainerKind::Fraction {
                numerator,
                denominator,
            } => numerator == &child_id || denominator == &child_id,
            ContainerKind::SubScript { sequence } | ContainerKind::SuperScript { sequence } => {
                sequence == &child_id
            }
        } {
            if let Some(ref mut highlight_path) = cursor.highlight {
                highlight_path.ascend_raw(child_id, self.id());
            };

            Some(cursor.with_pos(get_left_of_container(self)))
        } else {
            None
        }
    }

    fn jump_right(&self, mut cursor: Cursor) -> Option<Cursor> {
        let child_id = cursor.sequence_id();

        if match self.kind() {
            ContainerKind::Fraction {
                numerator,
                denominator,
            } => numerator == &child_id || denominator == &child_id,
            ContainerKind::SubScript { sequence } | ContainerKind::SuperScript { sequence } => {
                sequence == &child_id
            }
        } {
            if let Some(ref mut highlight_path) = cursor.highlight {
                highlight_path.ascend_raw(child_id, self.id());
            };

            Some(cursor.with_pos(get_right_of_container(self)))
        } else {
            None
        }
    }

    fn leftmost_cursor(&self) -> CursorPos {
        let sequence = match self.kind() {
            ContainerKind::Fraction {
                numerator: sequence,
                ..
            }
            | ContainerKind::SubScript { sequence }
            | ContainerKind::SuperScript { sequence } => *sequence,
        };

        let sequence = self.tree().get_sequence(sequence).unwrap();
        sequence.leftmost_cursor()
    }

    fn rightmost_cursor(&self) -> CursorPos {
        let sequence = match self.kind() {
            ContainerKind::Fraction {
                denominator: sequence,
                ..
            }
            | ContainerKind::SubScript { sequence }
            | ContainerKind::SuperScript { sequence } => *sequence,
        };

        let sequence = self.tree().get_sequence(sequence).unwrap();
        sequence.rightmost_cursor()
    }
}

fn get_right_of_container(container: &ContainerRef<'_>) -> CursorPos {
    let parent = container.parent().unwrap();

    let parent_index = parent
        .children()
        .into_iter()
        .position(|child| {
            matches!(
                child,
                ChildRef::Container(container_ref) if container_ref.id() == container.id()
            )
        })
        .expect("Parent should have this as a child");

    CursorPos {
        child_index: ChildIdx::Item {
            child_idx: parent_index,
            text_idx: TextIdx::None,
        },
        sequence_id: parent.id(),
    }
}

fn get_left_of_container(container: &ContainerRef<'_>) -> CursorPos {
    let parent = container.parent().unwrap();

    let parent_index = parent
        .children()
        .into_iter()
        .position(|child| {
            matches!(
                child,
                ChildRef::Container(container_ref) if container_ref.id() == container.id()
            )
        })
        .expect("Parent should have this as a child");

    CursorPos {
        child_index: parent_index
            .checked_sub(1)
            .map(|idx| ChildIdx::Item {
                child_idx: idx,
                text_idx: match parent
                    .get_child(idx)
                    .expect("Is before the current index which does exist")
                {
                    ChildRef::Atom(Atom::Text(text))
                        if let Some(text_idx) = text_grapheme_count(text).checked_sub(1) =>
                    {
                        TextIdx::Idx(text_idx)
                    }
                    _ => TextIdx::None,
                },
            })
            .unwrap_or(ChildIdx::Start),
        sequence_id: parent.id(),
    }
}
