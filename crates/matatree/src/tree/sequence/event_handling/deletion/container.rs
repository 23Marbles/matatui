use crate::{
    editor::cursor::{CursorControl, CursorPos},
    tree::{
        Brackets, ContainerKind, ContainerMut, event_handling::deletion::flatten_container_upwards,
    },
};

pub fn container_handle_delete(mut container: ContainerMut<'_>, _cursor: &CursorPos) -> CursorPos {
    let leftmost_cursor = container.as_ref().leftmost_cursor();

    match &mut container.kind {
        crate::tree::ContainerKind::Brackets {
            bracket_type: Brackets::PartialBracketsStart,
            ..
        } => flatten_container_upwards(container, &leftmost_cursor),
        ContainerKind::Brackets { bracket_type, .. } if *bracket_type == Brackets::BracketsFull => {
            *bracket_type = Brackets::PartialBracketsEnd;
            leftmost_cursor
        }
        _ => leftmost_cursor,
    }
}

pub fn container_handle_backspace(
    mut container: ContainerMut<'_>,
    _cursor: &CursorPos,
) -> CursorPos {
    let rightmost_cursor = container.as_ref().rightmost_cursor();

    match &mut container.kind {
        crate::tree::ContainerKind::Brackets {
            bracket_type: Brackets::PartialBracketsEnd,
            ..
        } => flatten_container_upwards(container, &rightmost_cursor),
        ContainerKind::Brackets { bracket_type, .. } if *bracket_type == Brackets::BracketsFull => {
            *bracket_type = Brackets::PartialBracketsStart;
            rightmost_cursor
        }
        _ => rightmost_cursor,
    }
}
