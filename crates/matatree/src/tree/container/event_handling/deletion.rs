use crate::editor::{
    cursor::{Cursor, CursorControl, CursorPos},
    event,
};

use super::super::*;

pub(super) fn handle_delete(
    container: ContainerMut<'_>,
    cursor: &mut Cursor,
) -> Option<event::Event> {
    // Use the short circuiting properties by putting is_highlight first
    if cursor.highlight.is_some()
        || cursor.pos()
            != container
                .tree()
                .get_sequence(match container.kind() {
                    ContainerKind::Fraction {
                        numerator: sequence,
                        ..
                    }
                    | ContainerKind::Brackets {
                        bracket_type: Brackets::PartialBracketsEnd,
                        sequence,
                    }
                    | ContainerKind::SubScript { sequence }
                    | ContainerKind::SuperScript { sequence } => *sequence,
                    // I don't really think delete key makes sense here
                    ContainerKind::Sum { .. } | ContainerKind::Product { .. } => {
                        return Some(event::Event::Delete);
                    }
                    ContainerKind::Brackets {
                        bracket_type: Brackets::PartialBracketsStart,
                        ..
                    } => {
                        return Some(event::Event::Delete);
                    }
                    ContainerKind::Brackets {
                        bracket_type: Brackets::BracketsFull,
                        sequence,
                    } => {
                        if cursor.pos()
                            != container
                                .tree()
                                .get_sequence(*sequence)
                                .unwrap()
                                .rightmost_cursor()
                        {
                            return Some(event::Event::Delete);
                        }

                        let sequence_id = *sequence;

                        let mut container = container;

                        let ContainerKind::Brackets { bracket_type, .. } = &mut container.kind
                        else {
                            unreachable!()
                        };

                        *bracket_type = Brackets::PartialBracketsStart;

                        let idx = container.parent_idx();

                        container.tree.move_children(
                            container.parent_id(),
                            idx + 1..,
                            sequence_id,
                            cursor.child_index,
                        );

                        return None;
                    }
                })
                .unwrap()
                .rightmost_cursor()
    {
        return Some(event::Event::Delete);
    };

    *cursor = Cursor::from_parts(flatten_container_upwards(container, &cursor.pos()), None);

    None
}

pub(super) fn handle_backspace(
    container: ContainerMut<'_>,
    cursor: &mut Cursor,
) -> Option<event::Event> {
    // Use the short circuiting properties by putting is_highlight first
    if cursor.highlight.is_some()
        || !(match container.kind() {
            ContainerKind::Fraction {
                denominator: sequence,
                ..
            }
            | ContainerKind::Brackets {
                bracket_type: Brackets::PartialBracketsStart,
                sequence,
            }
            | ContainerKind::SubScript { sequence }
            | ContainerKind::SuperScript { sequence } => cursor.sequence_id() == *sequence,
            ContainerKind::Sum {
                upper_bound,
                variable_definition,
            }
            | ContainerKind::Product {
                upper_bound,
                variable_definition,
            } => {
                cursor.sequence_id() == *upper_bound || cursor.sequence_id() == *variable_definition
            }
            ContainerKind::Brackets {
                bracket_type: Brackets::PartialBracketsEnd,
                ..
            } => return Some(event::Event::Backspace),
            ContainerKind::Brackets {
                bracket_type: Brackets::BracketsFull,
                sequence,
            } => {
                if cursor.sequence_id() != *sequence || cursor.child_index() != 0 {
                    return Some(event::Event::Backspace);
                }

                let sequence_id = *sequence;

                let mut container = container;

                let ContainerKind::Brackets { bracket_type, .. } = &mut container.kind else {
                    unreachable!()
                };

                *bracket_type = Brackets::PartialBracketsEnd;

                let idx = container.parent_idx();

                container
                    .tree
                    .move_children(container.parent_id(), ..idx, sequence_id, 0);

                cursor.set_pos(CursorPos {
                    sequence_id,
                    child_index: idx,
                });

                return None;
            }
        } && cursor.child_index() == 0)
    {
        return Some(event::Event::Backspace);
    };

    *cursor = Cursor::from_parts(flatten_container_upwards(container, &cursor.pos()), None);

    None
}

pub fn flatten_container_upwards(container: ContainerMut<'_>, cursor: &CursorPos) -> CursorPos {
    let sequence_ids = container.kind.seq_ids();

    let (parent, index) = container.into_parent_mut_with_child_idx();

    let parent_id = parent.id();
    let tree = parent.into_tree_mut();

    let mut offset_idx = 0;

    let mut new_cursor = None;

    for id in sequence_ids {
        let child_len = tree.get_sequence(id).unwrap().child_count();

        tree.move_children(id, .., parent_id, index + offset_idx);

        if id == cursor.sequence_id {
            new_cursor = Some(CursorPos {
                sequence_id: parent_id,
                child_index: index + offset_idx + cursor.child_index,
            })
        }

        offset_idx += child_len;

        tree.clear_sequence(id);
    }

    let new_container_idx = index + offset_idx;

    tree.get_sequence_mut(parent_id)
        .unwrap()
        .delete_child(new_container_idx);

    if parent_id == cursor.sequence_id && cursor.child_index > index {
        new_cursor = Some(CursorPos {
            sequence_id: parent_id,
            child_index: cursor.child_index + offset_idx,
        })
    }

    new_cursor.unwrap_or(*cursor)
}
