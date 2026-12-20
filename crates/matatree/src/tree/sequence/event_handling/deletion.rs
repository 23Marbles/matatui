use crate::{
    editor::cursor::{Cursor, CursorControl},
    tree::{
        Atom, Child, ChildMut, SequenceMut,
        sequence::event_handling::insert_item::operator::OPERATOR_COMBINATIONS,
    },
};

pub fn handle_backspace(sequence: &mut SequenceMut<'_>, cursor: &mut Cursor) {
    if cursor.child_index() == 0 {
        return;
    };

    let prev_pos = cursor.pos();

    if let Some(highlight_range) = cursor.take_highlight_range(&sequence.as_ref()) {
        cursor.child_index = highlight_range.start;

        sequence.destroy_range(highlight_range);

        return;
    }

    if let Some(ChildMut::Atom(Atom::Operator(op))) = sequence.get_child_mut(cursor.child_index - 1)
    {
        for (first, _, res) in OPERATOR_COMBINATIONS {
            if *res == *op {
                *op = *first;
                return;
            }
        }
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
    if cursor.child_index() == sequence.children.len() {
        return;
    };

    if let Some(highlight_range) = cursor.take_highlight_range(&sequence.as_ref()) {
        cursor.child_index = highlight_range.start;

        sequence.destroy_range(highlight_range);

        return;
    } else if let Some(Child::Container(id)) = sequence.children.get(cursor.child_index()) {
        cursor.set_pos(
            sequence
                .tree()
                .get_container(*id)
                .unwrap()
                .leftmost_cursor(),
        );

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
