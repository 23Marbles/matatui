use crate::{
    editor::{
        cursor::Cursor,
        event::{CharInsertOptions, InsertItem},
    },
    tree::{
        SequenceMut,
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
