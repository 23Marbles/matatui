use std::iter::repeat_n;

use slotmap::SlotMap;

use crate::{
    editor::cursor::{Cursor, CursorPos},
    tree::{
        Atom, Child, ChildRef, Container, ContainerKind, Sequence, SequenceId, SequenceMut,
        sequence::event_handling::insert_item::char_handling::new_char_text_matches_take,
    },
};

type ChildFinder = Box<dyn FnMut(&ChildRef) -> bool>;

fn until_fraction_break_child_finder() -> ChildFinder {
    Box::new(|child| {
        matches!(child, ChildRef::Atom(Atom::Operator(_)))
            // matching products and sums
            || matches!(child, ChildRef::Container(conatainer_ref) if matches!(conatainer_ref.kind(), ContainerKind::Product { .. } | ContainerKind::Sum { .. }))
    })
}

pub(super) struct ContainerBlueprint {
    kind: ContainerKind,
    /// This is the sequence which any selected items will be placed into
    selection_id: Option<SequenceId>,
    /// If some if there is a left id expecting everything up to the closest pattern before the insertion point
    /// The function is non-inclusive
    left_id: Option<(SequenceId, ChildFinder)>,
    /// If some if there is a right id expecting everything up to the closest pattern after the insertion point
    right_id: Option<(SequenceId, ChildFinder)>,
    /// Where to put the cursor after creation
    default_cursor_pos: CursorCreationPos,
}

pub(super) fn create_container(
    sequence: &mut SequenceMut<'_>,
    container_creator: ContainerCreator,
    cursor: &mut Cursor,
) {
    let mut highlight_data = cursor
        .take_highlight_range(&sequence.as_ref())
        .map(|range| (sequence.children.drain(range.clone()).collect(), range));

    if let Some((highlight_children, highlight_range)) = highlight_data.take() {
        *cursor = Cursor::from_parts(
            container_creator.insert(sequence, highlight_range.start, Some(highlight_children)),
            None,
        );
    } else {
        *cursor = Cursor::from_parts(
            container_creator.insert(sequence, cursor.child_index(), None),
            None,
        );

        if let Some((children, _)) = highlight_data {
            let mut iter = children.into_iter();
            while let Some(Child::Container(id)) = iter.next() {
                sequence.tree.delete_container(id);
            }
        }
    }
}

pub(super) struct ContainerCreator {
    n_ids: usize,
    func: Box<dyn FnOnce(Vec<SequenceId>) -> ContainerBlueprint>,
}

impl ContainerKind {
    fn complete(&mut self) {
        match self {
            ContainerKind::Brackets { bracket_type, .. } => {
                *bracket_type = crate::tree::Brackets::BracketsFull
            }
            _ => (),
        }
    }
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

    pub fn insert(
        self,
        sequence: &mut SequenceMut<'_>,
        idx: usize,
        mut selected_children: Option<Vec<Child>>,
    ) -> CursorPos {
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
            selection_id,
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

        let insert_idx = if let Some(target_id) = selection_id
            && let Some(children) = selected_children.take()
        {
            sequence
                .tree
                .get_container_mut(container_id)
                .expect("Just inserted it")
                .kind
                .complete();

            let mut iter = children.iter();
            while let Some(Child::Container(id)) = iter.next() {
                sequence.tree.get_container_mut(*id).unwrap().parent_id = target_id
            }

            sequence.tree.get_sequence_mut(target_id).unwrap().children = children;

            idx
        } else {
            let removed_before = if let Some((seq_id, mut p)) = left_id {
                let start_idx = sequence
                    .as_ref()
                    .children()
                    .into_iter()
                    .take(idx)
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
                    .as_ref()
                    .children()
                    .into_iter()
                    .enumerate()
                    .skip(idx)
                    .find(|(_, child)| p(child))
                    .map_or(sequence.as_ref().child_count(), |(i, _)| i);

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

            idx - removed_before
        };

        if let Some(children) = selected_children {
            let mut iter = children.into_iter();
            while let Some(Child::Container(id)) = iter.next() {
                sequence.tree.delete_container(id);
            }
        }

        sequence
            .children
            .insert(insert_idx, Child::Container(container_id));

        match default_cursor_pos {
            CursorCreationPos::Start(sequence_id) => CursorPos {
                sequence_id,
                child_index: 0,
            },
            CursorCreationPos::BeforeInsert => CursorPos {
                sequence_id: sequence.id(),
                child_index: insert_idx,
            },
            CursorCreationPos::Raw(cursor_pos) => cursor_pos,
            CursorCreationPos::AfterInsert => CursorPos {
                sequence_id: sequence.id(),
                child_index: insert_idx + 1,
            },
            CursorCreationPos::End(sequence_id) => {
                let child_index = sequence
                    .tree()
                    .get_sequence(sequence_id)
                    .unwrap()
                    .child_count();

                CursorPos {
                    sequence_id,
                    child_index,
                }
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[allow(unused, reason = "these may be used in the future")]
enum CursorCreationPos {
    Start(SequenceId),
    BeforeInsert,
    Raw(CursorPos),
    AfterInsert,
    End(SequenceId),
}

impl ContainerCreator {
    pub fn fraction() -> ContainerCreator {
        ContainerCreator::new(ContainerKind::fraction, |kind, ids| ContainerBlueprint {
            kind,
            selection_id: Some(ids[0]),
            left_id: Some((ids[0], until_fraction_break_child_finder())),
            right_id: None,
            default_cursor_pos: CursorCreationPos::Start(ids[1]),
        })
    }

    pub fn super_script() -> ContainerCreator {
        ContainerCreator::new(ContainerKind::super_script, |kind, ids| {
            ContainerBlueprint {
                kind,
                selection_id: Some(ids[0]),
                left_id: None,
                right_id: None,
                default_cursor_pos: CursorCreationPos::Start(ids[0]),
            }
        })
    }

    pub fn sub_script() -> ContainerCreator {
        ContainerCreator::new(ContainerKind::sub_script, |kind, ids| ContainerBlueprint {
            kind,
            selection_id: Some(ids[0]),
            left_id: None,
            right_id: None,
            default_cursor_pos: CursorCreationPos::Start(ids[0]),
        })
    }

    pub fn product() -> ContainerCreator {
        ContainerCreator::new(ContainerKind::product, |kind, _| ContainerBlueprint {
            kind,
            selection_id: None,
            left_id: None,
            right_id: None,
            default_cursor_pos: CursorCreationPos::AfterInsert,
        })
    }

    pub fn sum() -> ContainerCreator {
        ContainerCreator::new(ContainerKind::sum, |kind, _| ContainerBlueprint {
            kind,
            selection_id: None,
            left_id: None,
            right_id: None,
            default_cursor_pos: CursorCreationPos::AfterInsert,
        })
    }

    pub fn end_brackets() -> ContainerCreator {
        ContainerCreator::new(ContainerKind::partial_brackets_end, |kind, ids| {
            ContainerBlueprint {
                kind,
                selection_id: Some(ids[0]),
                left_id: Some((ids[0], Box::new(|_| false))),
                right_id: None,
                default_cursor_pos: CursorCreationPos::AfterInsert,
            }
        })
    }

    pub fn start_brackets() -> ContainerCreator {
        ContainerCreator::new(ContainerKind::partial_brackets_start, |kind, ids| {
            ContainerBlueprint {
                kind,
                selection_id: Some(ids[0]),
                left_id: None,
                right_id: Some((ids[0], Box::new(|_| false))),
                default_cursor_pos: CursorCreationPos::Start(ids[0]),
            }
        })
    }
}

type ContainerAlias = (&'static str, fn() -> ContainerCreator);

static CONTAINER_ALIASES: &[ContainerAlias] = &[
    ("\\frac", ContainerCreator::fraction),
    ("/", ContainerCreator::fraction),
    ("\\super", ContainerCreator::super_script),
    ("^", ContainerCreator::super_script),
    ("\\sub", ContainerCreator::sub_script),
    ("_", ContainerCreator::sub_script),
    ("sum", ContainerCreator::sum),
    ("\\prod", ContainerCreator::product),
    ("product", ContainerCreator::product),
    (")", ContainerCreator::end_brackets),
    ("(", ContainerCreator::start_brackets),
];

#[must_use = "the sequence is mutated with the expectation that the container will be added"]
pub(super) fn char_to_container(
    sequence: &mut SequenceMut<'_>,
    cursor: &mut Cursor,
    ch: char,
) -> Option<ContainerCreator> {
    for (alias, func) in CONTAINER_ALIASES {
        if !alias.contains(ch) {
            continue;
        }

        if new_char_text_matches_take(sequence, cursor, alias, ch) {
            return Some(func());
        }
    }

    None
}
