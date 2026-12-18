use crate::{
    editor::cursor::Cursor,
    tree::{Atom, Child, ChildMut, OperatorKind, SequenceMut},
};

type OperatorCombinations = (OperatorKind, OperatorKind, OperatorKind);

static OPERATOR_COMBINATIONS: &[OperatorCombinations] = &[
    (
        OperatorKind::GreaterThan,
        OperatorKind::Equal,
        OperatorKind::GreaterThanOrEqual,
    ),
    (
        OperatorKind::LessThan,
        OperatorKind::Equal,
        OperatorKind::LessThanOrEqual,
    ),
];

pub fn insert_op(sequence: &mut SequenceMut<'_>, new_op: OperatorKind, cursor: &mut Cursor) {
    let idx = cursor.child_index();

    if let Some(ChildMut::Atom(Atom::Operator(prev_op))) = idx
        .checked_sub(1)
        .and_then(|idx| sequence.get_child_mut(idx))
    {
        for (prev, new, res) in OPERATOR_COMBINATIONS {
            if prev == prev_op && new == &new_op {
                *prev_op = *res;
            }
        }
    } else if let Some(ChildMut::Atom(Atom::Operator(next_op))) = sequence.get_child_mut(idx) {
        for (new, next, res) in OPERATOR_COMBINATIONS {
            if next == next_op && new == &new_op {
                *next_op = *res;
                cursor.set_index(idx + 1);
            }
        }
    } else {
        sequence
            .children
            .insert(idx, Child::Atom(Atom::Operator(new_op)));

        cursor.set_index(idx + 1);
    }
}
