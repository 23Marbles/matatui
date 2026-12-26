use crate::{
    editor::cursor::{Cursor, CursorControl},
    tree::{
        Atom, Child, ChildMut, ChildRef, SequenceMut,
        sequence::event_handling::insert_item::operator::OPERATOR_COMBINATIONS,
    },
};

mod container;

pub fn handle_backspace(sequence: &mut SequenceMut<'_>, cursor: &mut Cursor) {
    let prev_pos = cursor.pos();

    if let Some(highlight_range) = cursor.take_highlight_range(&sequence.as_ref()) {
        cursor.child_index = highlight_range.start;

        sequence.destroy_range(highlight_range);

        return;
    }

    if cursor.child_index() == 0 {
        if let Some(new_cursor) = sequence.as_ref().move_left(cursor.clone()) {
            *cursor = new_cursor
        }

        return;
    };

    if let Some(ChildMut::Atom(Atom::Operator(op))) = sequence.get_child_mut(cursor.child_index - 1)
    {
        for (first, _, res) in OPERATOR_COMBINATIONS {
            if *res == *op {
                *op = *first;
                return;
            }
        }
    }

    if let Some(ChildRef::Container(container)) = cursor
        .child_index()
        .checked_sub(1)
        .and_then(|idx| sequence.get_child(idx))
    {
        let id = container.id();

        cursor.set_pos(container::container_handle_backspace(
            sequence.tree.get_container_mut(id).unwrap(),
            &cursor.pos(),
        ));

        return;
    }

    *cursor = sequence
        .as_ref()
        .move_left(cursor.clone())
        .expect("Already checked current idx isn't 0");

    // Checks if it has moved into a different container
    if prev_pos.sequence_id != cursor.sequence_id() {
        return;
    }

    sequence.delete_child(cursor.child_index());
}

pub fn handle_delete(sequence: &mut SequenceMut<'_>, cursor: &mut Cursor) {
    if let Some(highlight_range) = cursor.take_highlight_range(&sequence.as_ref()) {
        cursor.child_index = highlight_range.start;

        sequence.destroy_range(highlight_range);

        return;
    } else if cursor.child_index() >= sequence.children.len() {
        if let Some(new_cursor) = sequence.as_ref().move_right(cursor.clone()) {
            *cursor = new_cursor
        }

        return;
    } else if let Some(Child::Container(id)) = sequence.children.get(cursor.child_index()) {
        cursor.set_pos(container::container_handle_delete(
            sequence.tree.get_container_mut(*id).unwrap(),
            &cursor.pos(),
        ));

        return;
    } else if let Some(ChildMut::Atom(Atom::Operator(op))) =
        sequence.get_child_mut(cursor.child_index)
    {
        for (_, second, res) in OPERATOR_COMBINATIONS {
            if *res == *op {
                *op = *second;
                return;
            }
        }
    }

    sequence.delete_child(cursor.child_index());
}
