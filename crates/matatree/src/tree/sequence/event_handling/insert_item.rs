use std::iter::repeat_n;

use slotmap::SlotMap;

use crate::{
    editor::{
        cursor::{ChildIdx, Cursor, CursorControl},
        event::{CharInsertOptions, InsertItem},
    },
    tree::{
        Atom, Child, Container, ContainerKind, OperatorKind, Sequence, SequenceId, SequenceMut,
        sequence::text::CursorTextMut,
    },
};

type ChildFinder = Box<dyn FnMut(&Child) -> bool>;

fn until_operator_child_finder() -> ChildFinder {
    Box::new(|child| matches!(child, Child::Atom(Atom::Operator(_))))
}

struct ContainerBlueprint {
    kind: ContainerKind,
    /// If some if there is a left id expecting everything up to the closest pattern before the insertion point
    /// The function is non-inclusive
    ///
    left_id: Option<(SequenceId, ChildFinder)>,
    /// If some if there is a right id expecting everything up to the closest pattern after the insertion point
    right_id: Option<(SequenceId, ChildFinder)>,
    /// Where to put the cursor after creation
    default_cursor_pos: Cursor,
}

struct ContainerCreator {
    n_ids: usize,
    func: Box<dyn FnOnce(Vec<SequenceId>) -> ContainerBlueprint>,
}

impl ContainerCreator {
    pub fn new<const N: usize>(
        kind_func: impl FnOnce([SequenceId; N]) -> ContainerKind + 'static,
        blueprint_maker: impl FnOnce(ContainerKind, Vec<SequenceId>) -> ContainerBlueprint + 'static,
    ) -> Self {
        Self {
            n_ids: N,
            func: Box::new(|ids| blueprint_maker(kind_func(*ids.as_array().unwrap()), ids)),
        }
    }

    pub fn insert(self, sequence: &mut SequenceMut<'_>, idx: usize, cursor: &mut Cursor) {
        let Self { n_ids, func } = self;

        assert!(
            idx <= sequence.as_ref().child_count(),
            "Insertion index out of bounds"
        );

        let child_seq_ids = repeat_n(SlotMap::insert, n_ids)
            .map(|f| f(&mut sequence.tree.sequences, Sequence::new_unchecked(None)))
            .collect::<Vec<_>>();

        let ContainerBlueprint {
            kind,
            left_id,
            right_id,
            default_cursor_pos,
        } = func(child_seq_ids.clone());

        let container_id = sequence
            .tree
            .containers
            .insert(Container::new_unchecked(sequence.id(), kind));

        for id in child_seq_ids {
            sequence
                .tree
                .sequences
                .get_mut(id)
                .expect("Just inserted this sequence")
                .parent = Some(container_id);
        }

        let removed_before = if let Some((seq_id, mut p)) = left_id {
            let start_idx = sequence.children[..idx]
                .iter()
                .enumerate()
                .rfind(|(_, child)| p(child))
                .map_or(0, |(i, _)| i + 1);

            let moved_children = sequence.children.drain(start_idx..idx).collect::<Vec<_>>();

            for child in &moved_children {
                if let Child::Container(id) = child {
                    sequence
                        .tree
                        .containers
                        .get_mut(*id)
                        .expect("The child just taken has come from the tree so should exist")
                        .parent_id = seq_id
                }
            }

            sequence
                .tree
                .sequences
                .get_mut(seq_id)
                .expect("Self should have a know index")
                .children
                .splice(0..0, moved_children);

            idx - start_idx
        } else {
            0
        };

        if let Some((seq_id, mut p)) = right_id {
            let end_idx = sequence
                .children
                .iter()
                .enumerate()
                .skip(idx)
                .find(|(_, child)| p(child))
                .map_or(0, |(i, _)| i);

            let mut moved_children = sequence.children.drain(idx..end_idx).collect::<Vec<_>>();

            for child in &moved_children {
                if let Child::Container(id) = child {
                    sequence
                        .tree
                        .containers
                        .get_mut(*id)
                        .expect("The child just taken has come from the tree so should exist")
                        .parent_id = seq_id
                }
            }

            sequence
                .tree
                .sequences
                .get_mut(seq_id)
                .expect("Self should have a know index")
                .children
                .append(&mut moved_children);
        }

        sequence
            .children
            .insert(idx - removed_before, Child::Container(container_id));

        *cursor = default_cursor_pos
    }
}

impl ContainerCreator {
    fn fraction() -> ContainerCreator {
        ContainerCreator::new(ContainerKind::fraction, |kind, ids| ContainerBlueprint {
            kind,
            left_id: Some((ids[0], until_operator_child_finder())),
            right_id: None,
            default_cursor_pos: Cursor::new_raw(ids[1], ChildIdx::Start),
        })
    }

    fn super_script() -> ContainerCreator {
        ContainerCreator::new(ContainerKind::super_script, |kind, ids| {
            ContainerBlueprint {
                kind,
                left_id: None,
                right_id: None,
                default_cursor_pos: Cursor::new_raw(ids[0], ChildIdx::Start),
            }
        })
    }

    fn sub_script() -> ContainerCreator {
        ContainerCreator::new(ContainerKind::sub_script, |kind, ids| ContainerBlueprint {
            kind,
            left_id: None,
            right_id: None,
            default_cursor_pos: Cursor::new_raw(ids[0], ChildIdx::Start),
        })
    }
}

pub(super) fn handle(
    sequence: &mut SequenceMut<'_>,
    item: InsertItem,
    char_insertion_options: CharInsertOptions,
    cursor: &mut Cursor,
) {
    enum ChildCreator {
        Operator(OperatorKind),
        Container(ContainerCreator),
        Char(char),
    }

    let child = match item {
        InsertItem::Fraction => ChildCreator::Container(ContainerCreator::fraction()),
        InsertItem::SuperScript => ChildCreator::Container(ContainerCreator::super_script()),
        InsertItem::SubScript => ChildCreator::Container(ContainerCreator::sub_script()),
        InsertItem::Operator(operator_kind) => ChildCreator::Operator(operator_kind),
        InsertItem::Char(ch) => {
            if char_insertion_options.contains(CharInsertOptions::IMPLICIT_OPERATORS)
                && let Some(kind) = OperatorKind::from_char(ch)
            {
                ChildCreator::Operator(kind)
            } else if char_insertion_options.contains(CharInsertOptions::IMPLICIT_CONTAINERS) {
                match ch {
                    '/' => ChildCreator::Container(ContainerCreator::fraction()),
                    '^' => ChildCreator::Container(ContainerCreator::super_script()),
                    '_' => ChildCreator::Container(ContainerCreator::sub_script()),
                    ch => ChildCreator::Char(ch),
                }
            } else {
                ChildCreator::Char(ch)
            }
        }
    };

    match sequence.text_around_cursor(cursor.child_index()) {
        CursorTextMut::MutText {
            child_idx,
            cursor_idx,
            text,
        } => match child {
            ChildCreator::Char(ch) => {
                text.insert(cursor_idx, ch);
            }
            child => {
                let offset = if cursor_idx == 0 {
                    0
                } else {
                    let remaining = text.split_off(cursor_idx);

                    if !remaining.is_empty() {
                        sequence.insert_atom(child_idx + 1, Atom::Text(remaining));
                    };

                    1
                };

                match child {
                    ChildCreator::Operator(operator_kind) => {
                        sequence.insert_atom(child_idx + offset, Atom::Operator(operator_kind))
                    }
                    ChildCreator::Container(container_creator) => {
                        container_creator.insert(sequence, child_idx + offset, cursor);
                        return;
                    }
                    ChildCreator::Char(_) => unreachable!("Already matched this branch"),
                }
            }
        },
        CursorTextMut::NoText { child_idx } => match child {
            ChildCreator::Char(ch) => {
                sequence.insert_atom(child_idx, Atom::Text(ch.to_string()));
            }
            child => match child {
                ChildCreator::Operator(operator_kind) => sequence
                    .children
                    .insert(child_idx, Child::Atom(Atom::Operator(operator_kind))),
                ChildCreator::Container(container_creator) => {
                    container_creator.insert(sequence, child_idx, cursor);
                    return;
                }
                ChildCreator::Char(_) => unreachable!("Already matched this branch"),
            },
        },
    }

    *cursor = sequence.as_ref().move_right(cursor.clone()).unwrap();
}
