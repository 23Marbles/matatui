use crate::editor::cursor::{ChildIdx, TextIdx};
use crate::tree::{Atom, ChildRef, ContainerKind, ContainerRef};

use super::super::{Cursor, CursorControl};
use super::text_grapheme_count;

/// Only used by SequenceRef<'_>
impl CursorControl for ContainerRef<'_> {
    fn move_left(&self, cursor: Cursor) -> Option<Cursor> {
        let child_id = cursor.sequence_id();

        match self.kind() {
            ContainerKind::Fraction {
                numerator,
                denominator,
            } => {
                if numerator == &child_id {
                    Some(get_left_of_container(self))
                } else if denominator == &child_id {
                    let sequence = self.tree().get_sequence(*numerator).unwrap();

                    Some(sequence.rightmost_cursor())
                } else {
                    None
                }
            }
            ContainerKind::SubScript { sequence } | ContainerKind::SuperScript { sequence } => {
                if sequence == &child_id {
                    Some(get_left_of_container(self))
                } else {
                    None
                }
            }
        }
    }

    fn move_right(&self, cursor: Cursor) -> Option<Cursor> {
        let child_id = cursor.sequence_id();

        match self.kind() {
            ContainerKind::Fraction {
                numerator,
                denominator,
            } => {
                if numerator == &child_id {
                    let sequence = self.tree().get_sequence(*denominator).unwrap();

                    Some(sequence.leftmost_cursor())
                } else if denominator == &child_id {
                    Some(get_right_of_container(self))
                } else {
                    None
                }
            }
            ContainerKind::SubScript { sequence } | ContainerKind::SuperScript { sequence } => {
                if child_id == *sequence {
                    Some(get_right_of_container(self))
                } else {
                    None
                }
            }
        }
    }

    fn jump_left(&self, cursor: Cursor) -> Option<Cursor> {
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
            Some(get_left_of_container(self))
        } else {
            None
        }
    }

    fn jump_right(&self, cursor: Cursor) -> Option<Cursor> {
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
            Some(get_right_of_container(self))
        } else {
            None
        }
    }

    fn leftmost_cursor(&self) -> Cursor {
        let sequence = match self.kind() {
            ContainerKind::Fraction {
                numerator: sequence,
                ..
            }
            | ContainerKind::SubScript { sequence }
            | ContainerKind::SuperScript { sequence } => *sequence,
        };

        Cursor {
            sequence_id: sequence,
            child_index: ChildIdx::Start,
            highlight: None,
        }
    }

    fn rightmost_cursor(&self) -> Cursor {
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

fn get_right_of_container(container: &ContainerRef<'_>) -> Cursor {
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

    Cursor {
        sequence_id: parent.id(),
        child_index: ChildIdx::Item {
            child_idx: parent_index,
            text_idx: TextIdx::None,
        },
        highlight: None,
    }
}

fn get_left_of_container(container: &ContainerRef<'_>) -> Cursor {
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

    Cursor {
        sequence_id: parent.id(),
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
        highlight: None,
    }
}
