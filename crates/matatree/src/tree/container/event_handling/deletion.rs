use crate::editor::{
    cursor::{Cursor, CursorControl, CursorPos},
    event,
};

use super::super::*;

pub(super) fn handle_delete(
    container: ContainerMut<'_>,
    cursor: &mut Cursor,
) -> Option<event::Event> {
    if !match container.kind() {
        ContainerKind::Fraction {
            numerator,
            denominator,
        } => {
            cursor.pos()
                == container
                    .tree()
                    .get_sequence(*numerator)
                    .unwrap()
                    .rightmost_cursor()
                || cursor.pos()
                    == container
                        .tree()
                        .get_sequence(*denominator)
                        .unwrap()
                        .rightmost_cursor()
        }
        ContainerKind::SubScript { sequence } | ContainerKind::SuperScript { sequence } => {
            cursor.pos()
                == container
                    .tree
                    .get_sequence(*sequence)
                    .unwrap()
                    .rightmost_cursor()
        }
    } || cursor.highlight.is_some()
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
    if !match container.kind() {
        ContainerKind::Fraction {
            numerator,
            denominator,
        } => {
            cursor.sequence_id() == *numerator && cursor.child_index() == 0
                || cursor.sequence_id() == *denominator && cursor.child_index() == 0
        }
        ContainerKind::SubScript { sequence } | ContainerKind::SuperScript { sequence } => {
            cursor.sequence_id() == *sequence && cursor.child_index() == 0
        }
    } || cursor.highlight.is_some()
    {
        return Some(event::Event::Backspace);
    };

    *cursor = Cursor::from_parts(flatten_container_upwards(container, &cursor.pos()), None);

    None
}

pub fn flatten_container_upwards(container: ContainerMut<'_>, cursor: &CursorPos) -> CursorPos {
    let sequence_ids = match container.kind {
        ContainerKind::Fraction {
            numerator,
            denominator,
        } => vec![numerator, denominator],
        ContainerKind::SubScript { sequence } | ContainerKind::SuperScript { sequence } => {
            vec![sequence]
        }
    };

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
