use crate::{
    editor::{
        cursor::{Cursor, CursorPos},
        event::{CharInsertOptions, InsertItem},
    },
    tree::{
        Brackets, ChildMut, Container, ContainerKind, SequenceMut,
        sequence::event_handling::insert_item::{
            char_handling::handle_char,
            container::{ContainerCreator, create_container},
            operator::insert_op,
        },
    },
};

pub(super) mod char_handling;
pub(super) mod container;
pub(super) mod operator;

pub fn handle(
    sequence: &mut SequenceMut<'_>,
    item: InsertItem,
    char_insertion_options: CharInsertOptions,
    cursor: &mut Cursor,
) {
    if let Some(ChildMut::Container(Container {
        kind: ContainerKind::Brackets { bracket_type, .. },
        ..
    })) = cursor
        .child_index()
        .checked_sub(1)
        .and_then(|idx| sequence.get_child_mut(idx))
        && *bracket_type == Brackets::PartialBracketsStart
    {
        *bracket_type = Brackets::BracketsFull;

        if item == InsertItem::Char(')') {
            return;
        }
    }

    if let Some(ChildMut::Container(Container {
        kind:
            ContainerKind::Brackets {
                bracket_type,
                sequence: sequence_id,
            },
        ..
    })) = sequence.get_child_mut(cursor.child_index())
        && *bracket_type == Brackets::PartialBracketsEnd
    {
        *bracket_type = Brackets::BracketsFull;

        let sequence_id = *sequence_id;

        if item == InsertItem::Char('(') {
            cursor.set_pos(CursorPos {
                sequence_id,
                child_index: 0,
            });

            return;
        }
    }

    match item {
        InsertItem::Fraction => {
            create_container(sequence, ContainerCreator::fraction(), cursor);
        }
        InsertItem::SuperScript => {
            create_container(sequence, ContainerCreator::super_script(), cursor);
        }
        InsertItem::SubScript => {
            create_container(sequence, ContainerCreator::sub_script(), cursor);
        }
        InsertItem::Operator(operator_kind) => {
            insert_op(sequence, operator_kind, cursor);
        }
        InsertItem::Char(ch) => {
            handle_char(sequence, ch, char_insertion_options, cursor);
        }
    }
}
