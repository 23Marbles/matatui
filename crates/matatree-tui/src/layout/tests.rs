use matatree::{
    editor::{CursoredTree, Editor},
    tree::{Atom, ChildRef, ContainerKind, SequenceId, Tree},
};

use super::*;

fn tree_with_script(
    kind: impl FnOnce([SequenceId; 1]) -> ContainerKind,
) -> (Tree, ContainerKind, SequenceId) {
    let mut tree = Tree::new();
    let container_id = {
        let mut root = tree.get_sequence_mut(tree.root_id()).unwrap();
        root.add_atom(Atom::Char('x'));
        root.add_container(kind).unwrap()
    };
    let kind = tree.get_container(container_id).unwrap().kind().clone();
    let sequence = match &kind {
        ContainerKind::SubScript { sequence } | ContainerKind::SuperScript { sequence } => {
            *sequence
        }
        _ => panic!("Expected script"),
    };
    tree.get_sequence_mut(sequence)
        .unwrap()
        .add_atom(Atom::Char('2'));
    (tree, kind, sequence)
}

#[test]
fn cursor_after_fraction_tracks_the_following_atom() {
    let mut tree = Tree::new();
    {
        let mut root = tree.get_sequence_mut(tree.root_id()).unwrap();
        root.add_atom(Atom::Char('a'));
        root.add_container(ContainerKind::fraction).unwrap();
        root.add_atom(Atom::Char('b'));
    }

    let mut cursored_tree = CursoredTree::from_tree(tree);
    for _ in 0..4 {
        cursored_tree.move_right();
    }

    let layout = RatatuiLayout::layout_sequence(
        cursored_tree.tree().root(),
        false,
        Some(cursored_tree.cursor_ref()),
    );
    assert_eq!(
        layout.cursor_pos,
        // a --- B
        //       ^
        Some((matatree::layout::Position { x: 6, y: 1 }, 1))
    );
}

#[test]
fn subscript_layout_occupies_the_region_below_the_baseline() {
    let (tree, kind, sequence) =
        tree_with_script(|[sequence]| ContainerKind::sub_script([sequence]));
    let script = tree.get_container(
        tree.root()
            .children()
            .into_iter()
            .find_map(|child| match child {
                ChildRef::Container(container) => Some(container.id()),
                ChildRef::Atom(_) => None,
            })
            .unwrap(),
    );

    let layout = RatatuiLayout::layout_sequence(tree.root(), false, None);
    assert_eq!(layout.measurement.ascent, 1);
    assert_eq!(layout.measurement.descent, 1);

    let script_layout = RatatuiLayout::layout_container(script.unwrap(), false, None);
    assert_eq!(script_layout.measurement.ascent, 0);
    assert_eq!(script_layout.measurement.descent, 1);
    assert!(matches!(kind, ContainerKind::SubScript { sequence: id } if id == sequence));
}

#[test]
fn subscript_sequence_and_cursor_use_the_previous_descent() {
    let mut tree = Tree::new();
    tree.get_sequence_mut(tree.root_id())
        .unwrap()
        .add_atom(Atom::Char('x'));

    let mut cursored_tree = CursoredTree::from_tree(tree);
    cursored_tree.move_right();

    let layout = sub_script(
        cursored_tree.tree().root(),
        Some(cursored_tree.cursor_ref()),
        false,
        1,
        0,
    );

    let NodeKindRef::SingleSequence { child_sequence } = layout.kind else {
        panic!("Expected subscript sequence");
    };
    assert_eq!(child_sequence.position.y, 1);
    assert_eq!(
        layout.cursor_pos,
        Some((matatree::layout::Position { x: 1, y: 1 }, 1))
    );
}

#[test]
fn superscript_layout_occupies_the_region_above_the_baseline() {
    let (tree, kind, sequence) =
        tree_with_script(|[sequence]| ContainerKind::super_script([sequence]));
    let script = tree.get_container(
        tree.root()
            .children()
            .into_iter()
            .find_map(|child| match child {
                ChildRef::Container(container) => Some(container.id()),
                ChildRef::Atom(_) => None,
            })
            .unwrap(),
    );

    let layout = RatatuiLayout::layout_sequence(tree.root(), false, None);
    assert_eq!(layout.measurement.ascent, 2);
    assert_eq!(layout.measurement.descent, 0);

    let script_layout = RatatuiLayout::layout_container(script.unwrap(), false, None);
    assert_eq!(script_layout.measurement.ascent, 2);
    assert_eq!(script_layout.measurement.descent, 0);
    assert!(matches!(kind, ContainerKind::SuperScript { sequence: id } if id == sequence));
}

#[test]
fn consecutive_character_children_are_grouped_together() {
    let mut tree = Tree::new();
    {
        let mut root = tree.get_sequence_mut(tree.root_id()).unwrap();
        root.add_atom(Atom::Char('a'));
        root.add_atom(Atom::Char('b'));
        root.add_atom(Atom::Char('c'));
    }

    let layout = RatatuiLayout::layout_sequence(tree.root(), false, None);
    let NodeKindRef::Sequence { sequence } = layout.kind else {
        panic!("Expected sequence");
    };

    assert_eq!(
        sequence
            .iter()
            .map(|node| node.position.x)
            .collect::<Vec<_>>(),
        [0, 1, 2]
    );
}

#[test]
fn only_selected_character_children_are_highlighted() {
    let mut tree = Tree::new();
    {
        let mut root = tree.get_sequence_mut(tree.root_id()).unwrap();
        root.add_atom(Atom::Char('a'));
        root.add_atom(Atom::Char('b'));
        root.add_atom(Atom::Char('c'));
    }

    let mut cursored_tree = CursoredTree::from_tree(tree);
    cursored_tree.selection_move_right();

    let layout = RatatuiLayout::layout_sequence(
        cursored_tree.tree().root(),
        false,
        Some(cursored_tree.cursor_ref()),
    );
    let NodeKindRef::Sequence { sequence } = layout.kind else {
        panic!("Expected sequence");
    };

    assert_eq!(
        sequence
            .iter()
            .map(|node| node.highlighted)
            .collect::<Vec<_>>(),
        [true, false, false]
    );
}
