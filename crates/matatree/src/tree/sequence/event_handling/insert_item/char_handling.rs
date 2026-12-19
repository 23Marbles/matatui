use crate::{
    editor::{cursor::Cursor, event::CharInsertOptions},
    tree::{
        Atom, Child, ChildMut, OperatorKind, SequenceMut,
        sequence::{
            context::CursorContext,
            event_handling::insert_item::{container::char_to_container, operator::insert_op},
        },
    },
};

/// If it matches returns how far before and how far after match the str
fn new_char_text_matches(
    context: &CursorContext<'_>,
    text: &str,
    ch: char,
) -> Option<(usize, usize)> {
    let mut char_splits = Vec::new();

    let mut chars = text.char_indices().peekable();
    while let Some((i, i_ch)) = chars.find(|(_, c)| *c == ch) {
        // This is guaranteed to exist
        char_splits.push((&text[..i], &text[i + i_ch.len_utf8()..]));
    }

    for (prefix, suffix) in char_splits {
        if context.before_cursor_matches_text(prefix) && context.after_cursor_matches_text(suffix) {
            return Some((prefix.chars().count(), suffix.chars().count()));
        };
    }

    None
}

/// It runs [`new_char_text_matches()`] and then clips the resulting ranges
#[must_use = "the sequence is mutated"]
pub fn new_char_text_matches_take(
    sequence: &mut SequenceMut<'_>,
    cursor: &mut Cursor,
    text: &str,
    ch: char,
) -> bool {
    let context = sequence.cursor_context(cursor);

    let Some((left_len, right_len)) = new_char_text_matches(&context, text, ch) else {
        return false;
    };

    let left_cursor = context.left_cursor();
    let right_cursor = context.right_cursor();

    let _ = sequence
        .children
        .drain(right_cursor..right_cursor + right_len);

    let _ = sequence.children.drain(left_cursor - left_len..left_cursor);

    cursor.set_index(left_cursor - left_len);

    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tree::Tree;

    #[test]
    fn text_match_removes_suffix_after_left_drain() {
        let mut tree = Tree::new();
        {
            let mut sequence = tree.get_sequence_mut(tree.root_id()).unwrap();
            for ch in "ac".chars() {
                sequence.add_atom(Atom::Char(ch));
            }
        }

        let mut cursor = Cursor::new(&tree);
        cursor.set_index(1);
        let mut sequence = tree.get_sequence_mut(tree.root_id()).unwrap();

        assert!(new_char_text_matches_take(
            &mut sequence,
            &mut cursor,
            "abc",
            'b'
        ));
        assert_eq!(cursor.child_index(), 0);
        assert!(sequence.children.is_empty());
    }

    #[test]
    fn typing_container_alias_after_selection_does_not_use_stale_cursor() {
        let mut tree = Tree::new();
        {
            let mut sequence = tree.get_sequence_mut(tree.root_id()).unwrap();
            for ch in "ab".chars() {
                sequence.add_atom(Atom::Char(ch));
            }
        }

        let mut cursored_tree = crate::editor::CursoredTree::from_tree(tree);
        cursored_tree.selection_move_right();
        cursored_tree.selection_move_right();
        cursored_tree.handle_event_with_char_opt(
            crate::editor::event::Event::Insert(crate::editor::event::InsertItem::Char('/')),
            CharInsertOptions::IMPLICIT_OPERATORS,
        );

        assert_eq!(cursored_tree.sequence_at_cursor().child_count(), 0);
    }

    macro_rules! make_char_children {
        () => {
            &[] as &[Child]
        };
        ($($ch:literal)+) => {
            &[ $(Child::Atom(Atom::Char($ch))),+ ]
        };
    }

    macro_rules! make_cursor_char_context {
        ([$($ch_before:literal)*], [$($ch_after:literal)*]) => {
            CursorContext::Cursor {
                before_cursor: make_char_children!($($ch_before)*),
                after_cursor: make_char_children!($($ch_after)*),
            }
        };
        ([$($ch_before:literal)*], highlight = [$($ch_highlight:literal)*], [$($ch_after:literal)*]) => {
            CursorContext::Highlighted {
                before_highlight: make_char_children!($($ch_before)*),
                highlighted: make_char_children!($($ch_highlight)*),
                after_highlight: make_char_children!($($ch_after)*),
            }
        };
    }

    #[test]
    fn single_char_matches_with_prev_char_in_context() {
        assert!(new_char_text_matches(&make_cursor_char_context!(['a'], []), "b", 'b').is_some())
    }
}

type OperatorStrAlias = (&'static str, OperatorKind);

static OPERATOR_ALIASES: &[OperatorStrAlias] = &[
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

macro_rules! char_modify_previous_func {
    (
        $name:ident($var_name:ident: &$type:ty, new_char: char) {
            $($op:pat, $ch:pat => $res_op:expr,)*
        }

        $replace_name:ident();
    ) => {
        #[doc = concat!("Returns `Some` if the previous [`",
            stringify!($type),
            "`] should be replaced by the contained value"
        )]
        fn $name(
            $var_name: &$type,
            new_char: char,
        ) -> Option<$type> {
            match ($var_name, new_char) {
                $(($op, $ch) => Some($res_op),)*
                _ => None,
            }
        }

        #[doc = concat!("Returns `true` if the previous [`",
            stringify!($type),
            "`] has been replaced by the value returned from [`",
            stringify!($name),
            "`]"
        )]
        fn $replace_name(
            $var_name: &mut $type,
            new_char: char,
        ) -> bool {
            let Some(replacement) = $name($var_name, new_char) else {
                return false;
            };

            *$var_name = replacement;

            true
        }
    };
}

char_modify_previous_func! (
    char_modify_previous_char(prev_char: &char, new_char: char) {
        'i', '`' => 'î',
        'j', '`' => 'ĵ',
    }

    char_replace_previous_char();
);

pub(super) fn handle_char(
    sequence: &mut SequenceMut<'_>,
    ch: char,
    char_insertion_options: CharInsertOptions,
    cursor: &mut Cursor,
) {
    // Take the selected children out of the sequence
    let mut highlight_data = cursor
        .take_highlight_range(&sequence.as_ref())
        .map(|range| {
            cursor.child_index = range.start;
            (sequence.children.drain(range.clone()).collect(), range)
        });

    if char_insertion_options.contains(CharInsertOptions::IMPLICIT_CONTAINERS) {
        if let Some(container_creator) = char_to_container(sequence, cursor, ch) {
            if let Some((highlight_children, highlight_range)) = highlight_data.take() {
                *cursor = Cursor::from_parts(
                    container_creator.insert(
                        sequence,
                        highlight_range.start,
                        Some(highlight_children),
                    ),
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

            return;
        }
    }

    // DESTROY THE CHILDREN!!!

    if let Some((children, _)) = highlight_data {
        let mut iter = children.into_iter();
        while let Some(Child::Container(id)) = iter.next() {
            sequence.tree.delete_container(id);
        }
    }

    // From this point on the selected children are DESTROYED 😮
    // Therefore they cannot be used

    if let Some(idx) = cursor.child_index().checked_sub(1)
        && let Some(ChildMut::Atom(Atom::Char(prev_char))) = sequence.get_child_mut(idx)
        && char_replace_previous_char(prev_char, ch)
    {
        return;
    }

    if char_insertion_options.contains(CharInsertOptions::IMPLICIT_OPERATORS) {
        for (alias, new_op) in OPERATOR_ALIASES {
            if !new_char_text_matches_take(sequence, cursor, *alias, ch) {
                continue;
            }

            insert_op(sequence, *new_op, cursor);

            return;
        }
    }

    // Well done for getting this far, little `char` 😃
    // We will now just add you to the sequence

    let cursor_idx = cursor.child_index();

    sequence
        .children
        .insert(cursor_idx, Child::Atom(Atom::Char(ch)));

    cursor.set_index(cursor_idx + 1);
}
