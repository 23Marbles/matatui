use crate::editor::cursor::CursorPos;
use crate::tree::{ChildRef, ContainerKind, ContainerRef};

use super::super::{Cursor, CursorControl};

/// Only used by SequenceRef<'_>
impl CursorControl for ContainerRef<'_> {
    fn move_left(&self, mut cursor: Cursor) -> Option<Cursor> {
        let child_id = cursor.sequence_id();

        match self.kind() {
            ContainerKind::Sum {
                upper_bound: left_sequence,
                variable_definition: right_sequence,
            }
            | ContainerKind::Product {
                upper_bound: left_sequence,
                variable_definition: right_sequence,
            }
            | ContainerKind::Fraction {
                numerator: left_sequence,
                denominator: right_sequence,
            } => {
                if let Some(ref mut highlight_path) = cursor.highlight {
                    if left_sequence == &child_id || right_sequence == &child_id {
                        highlight_path.ascend_raw(child_id, self.id());
                    } else {
                        return None;
                    }
                } else if left_sequence != &child_id {
                    if right_sequence == &child_id {
                        let sequence = self.tree().get_sequence(*left_sequence).unwrap();

                        return Some(cursor.with_pos(sequence.rightmost_cursor()));
                    } else {
                        return None;
                    }
                }
            }
            ContainerKind::SubScript { sequence }
            | ContainerKind::SuperScript { sequence }
            | ContainerKind::Brackets { sequence }
            | ContainerKind::PartialBracketsStart { sequence }
            | ContainerKind::PartialBracketsEnd { sequence } => {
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
            ContainerKind::Sum {
                upper_bound: left_sequence,
                variable_definition: right_sequence,
            }
            | ContainerKind::Product {
                upper_bound: left_sequence,
                variable_definition: right_sequence,
            }
            | ContainerKind::Fraction {
                numerator: left_sequence,
                denominator: right_sequence,
            } => {
                if let Some(ref mut highlight_path) = cursor.highlight {
                    if left_sequence == &child_id || right_sequence == &child_id {
                        highlight_path.ascend_raw(child_id, self.id());
                    } else {
                        return None;
                    }
                } else if right_sequence != &child_id {
                    if left_sequence == &child_id {
                        let sequence = self.tree().get_sequence(*right_sequence).unwrap();

                        return Some(cursor.with_pos(sequence.leftmost_cursor()));
                    } else if right_sequence != &child_id {
                        return None;
                    };
                }
            }
            ContainerKind::SubScript { sequence }
            | ContainerKind::SuperScript { sequence }
            | ContainerKind::PartialBracketsStart { sequence }
            | ContainerKind::PartialBracketsEnd { sequence }
            | ContainerKind::Brackets { sequence } => {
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
            ContainerKind::Sum {
                upper_bound: left_sequence,
                variable_definition: right_sequence,
            }
            | ContainerKind::Product {
                upper_bound: left_sequence,
                variable_definition: right_sequence,
            }
            | ContainerKind::Fraction {
                numerator: left_sequence,
                denominator: right_sequence,
            } => left_sequence == &child_id || right_sequence == &child_id,
            ContainerKind::SubScript { sequence }
            | ContainerKind::SuperScript { sequence }
            | ContainerKind::PartialBracketsStart { sequence }
            | ContainerKind::PartialBracketsEnd { sequence }
            | ContainerKind::Brackets { sequence } => sequence == &child_id,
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
            ContainerKind::Sum {
                upper_bound: left_sequence,
                variable_definition: right_sequence,
            }
            | ContainerKind::Product {
                upper_bound: left_sequence,
                variable_definition: right_sequence,
            }
            | ContainerKind::Fraction {
                numerator: left_sequence,
                denominator: right_sequence,
            } => left_sequence == &child_id || right_sequence == &child_id,
            ContainerKind::SubScript { sequence }
            | ContainerKind::SuperScript { sequence }
            | ContainerKind::PartialBracketsStart { sequence }
            | ContainerKind::PartialBracketsEnd { sequence }
            | ContainerKind::Brackets { sequence } => sequence == &child_id,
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
            | ContainerKind::Sum {
                upper_bound: sequence,
                ..
            }
            | ContainerKind::Product {
                upper_bound: sequence,
                ..
            }
            | ContainerKind::SubScript { sequence }
            | ContainerKind::SuperScript { sequence }
            | ContainerKind::PartialBracketsStart { sequence }
            | ContainerKind::PartialBracketsEnd { sequence }
            | ContainerKind::Brackets { sequence } => *sequence,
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
            | ContainerKind::Sum {
                variable_definition: sequence,
                ..
            }
            | ContainerKind::Product {
                variable_definition: sequence,
                ..
            }
            | ContainerKind::SubScript { sequence }
            | ContainerKind::SuperScript { sequence }
            | ContainerKind::PartialBracketsStart { sequence }
            | ContainerKind::PartialBracketsEnd { sequence }
            | ContainerKind::Brackets { sequence } => *sequence,
        };

        let sequence = self.tree().get_sequence(sequence).unwrap();
        sequence.rightmost_cursor()
    }
}

fn get_right_of_container(container: &ContainerRef<'_>) -> CursorPos {
    let parent = container.parent();

    let container_idx = parent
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
        child_index: container_idx + 1,
        sequence_id: parent.id(),
    }
}

fn get_left_of_container(container: &ContainerRef<'_>) -> CursorPos {
    let parent = container.parent();

    let container_idx = parent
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
        child_index: container_idx,
        sequence_id: parent.id(),
    }
}
