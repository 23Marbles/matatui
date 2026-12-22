use crate::{
    editor::cursor::Cursor,
    tree::{Atom, Child, ChildMut, OperatorKind, SequenceMut},
};

type OperatorStrAlias = (&'static str, OperatorKind);

pub(super) static OPERATOR_ALIASES: &[OperatorStrAlias] = &[
    ("<", OperatorKind::LessThan),
    ("lt", OperatorKind::LessThan),
    ("le", OperatorKind::LessThanOrEqual),
    ("=", OperatorKind::Equal),
    ("equal", OperatorKind::Equal),
    (">", OperatorKind::GreaterThan),
    ("gt", OperatorKind::GreaterThan),
    ("ge", OperatorKind::GreaterThanOrEqual),
    ("+", OperatorKind::Add),
    ("add", OperatorKind::Add),
    ("-", OperatorKind::Sub),
    ("sub", OperatorKind::Sub),
    ("*", OperatorKind::Mul),
    ("mul", OperatorKind::Mul),
];

type OperatorCombinations = (OperatorKind, OperatorKind, OperatorKind);

pub static OPERATOR_COMBINATIONS: &[OperatorCombinations] = &[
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
                return;
            }
        }
    }

    if let Some(ChildMut::Atom(Atom::Operator(next_op))) = sequence.get_child_mut(idx) {
        for (new, next, res) in OPERATOR_COMBINATIONS {
            if next == next_op && new == &new_op {
                *next_op = *res;
                cursor.set_index(idx + 1);
                return;
            }
        }
    }

    sequence
        .children
        .insert(idx, Child::Atom(Atom::Operator(new_op)));

    cursor.set_index(idx + 1);
}

#[cfg(test)]
mod test {
    use crate::{
        editor::cursor::{Cursor, CursorPos},
        tree::{Child, Tree, sequence::event_handling::insert_item::operator::insert_op},
    };

    #[test]
    fn non_combined_operators_can_be_inserted_after_operators() {
        let mut tree = Tree::new();

        let mut sequence = tree.root_mut();

        sequence.insert_atom(
            0,
            crate::tree::Atom::Operator(crate::tree::OperatorKind::Add),
        );

        let mut cursor = Cursor::from_parts(
            CursorPos {
                sequence_id: sequence.id(),
                child_index: 1,
            },
            None,
        );

        insert_op(&mut sequence, crate::tree::OperatorKind::Add, &mut cursor);

        assert_eq!(
            sequence.children,
            vec![Child::Atom(crate::tree::Atom::Operator(crate::tree::OperatorKind::Add)); 2]
        );

        assert_eq!(cursor.child_index(), 2);
    }

    #[test]
    fn non_combined_operators_can_be_inserted_before_operators() {
        let mut tree = Tree::new();

        let mut sequence = tree.root_mut();

        sequence.insert_atom(
            0,
            crate::tree::Atom::Operator(crate::tree::OperatorKind::Add),
        );

        let mut cursor = Cursor::from_parts(
            CursorPos {
                sequence_id: sequence.id(),
                child_index: 0,
            },
            None,
        );

        insert_op(&mut sequence, crate::tree::OperatorKind::Add, &mut cursor);

        assert_eq!(
            sequence.children,
            vec![Child::Atom(crate::tree::Atom::Operator(crate::tree::OperatorKind::Add)); 2]
        );

        assert_eq!(cursor.child_index(), 1);
    }

    #[test]
    fn operators_combine_before() {
        let mut tree = Tree::new();

        let mut sequence = tree.root_mut();

        sequence.insert_atom(
            0,
            crate::tree::Atom::Operator(crate::tree::OperatorKind::Equal),
        );

        let mut cursor = Cursor::from_parts(
            CursorPos {
                sequence_id: sequence.id(),
                child_index: 0,
            },
            None,
        );

        insert_op(
            &mut sequence,
            crate::tree::OperatorKind::GreaterThan,
            &mut cursor,
        );

        assert_eq!(
            sequence.children,
            vec![Child::Atom(crate::tree::Atom::Operator(
                crate::tree::OperatorKind::GreaterThanOrEqual
            ))]
        );

        assert_eq!(cursor.child_index(), 1);
    }

    #[test]
    fn operators_combine_after() {
        let mut tree = Tree::new();

        let mut sequence = tree.root_mut();

        sequence.insert_atom(
            0,
            crate::tree::Atom::Operator(crate::tree::OperatorKind::GreaterThan),
        );

        let mut cursor = Cursor::from_parts(
            CursorPos {
                sequence_id: sequence.id(),
                child_index: 1,
            },
            None,
        );

        insert_op(&mut sequence, crate::tree::OperatorKind::Equal, &mut cursor);

        assert_eq!(
            sequence.children,
            vec![Child::Atom(crate::tree::Atom::Operator(
                crate::tree::OperatorKind::GreaterThanOrEqual
            ))]
        );

        assert_eq!(cursor.child_index(), 1);
    }
}
