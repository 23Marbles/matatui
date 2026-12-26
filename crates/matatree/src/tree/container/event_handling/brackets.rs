use crate::{
    editor::cursor::{Cursor, CursorControl, movement::container::get_right_of_container},
    tree::{Brackets, ContainerKind, ContainerMut},
};

/// # Panics
/// Panics if container is not of kind [`ContainerKind::Brackets`]
pub(crate) fn insert_bracket_end(container: &mut ContainerMut<'_>, cursor: &mut Cursor) {
    let ContainerKind::Brackets {
        bracket_type,
        sequence: sequence_id,
    } = &mut container.kind
    else {
        panic!("should only be called with kind `ContainerKind::Brackets`")
    };

    let sequence_id = *sequence_id;

    *bracket_type = Brackets::BracketsFull;

    let banished_range = cursor.child_index()..;

    let parent_idx = container.parent_idx();

    container.tree.move_children(
        sequence_id,
        banished_range,
        container.parent_id(),
        parent_idx + 1,
    );

    cursor.set_pos(get_right_of_container(&container.as_ref()));
}

/// # Panics
/// Panics if container is not of kind [`ContainerKind::Brackets`]
pub(crate) fn insert_bracket_start(container: &mut ContainerMut<'_>, cursor: &mut Cursor) {
    let ContainerKind::Brackets {
        bracket_type,
        sequence: sequence_id,
    } = &mut container.kind
    else {
        panic!("should only be called with kind `ContainerKind::Brackets`")
    };

    let sequence_id = *sequence_id;

    *bracket_type = Brackets::BracketsFull;

    let banished_range = ..cursor.child_index();

    let parent_idx = container.parent_idx();

    container.tree.move_children(
        sequence_id,
        banished_range,
        container.parent_id(),
        parent_idx,
    );

    cursor.set_pos(container.as_ref().leftmost_cursor());
}
