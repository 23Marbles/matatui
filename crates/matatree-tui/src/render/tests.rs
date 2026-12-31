use matatree::{
    editor::{CursoredTree, Editor},
    render::Renderer,
    tree::{Atom, ContainerKind, Tree},
};

use crate::layout::RatatuiLayout;

use super::*;

#[test]
fn renders_fraction_and_surrounding_atoms_on_expected_rows() {
    let mut tree = Tree::new();
    let fraction_id = {
        let mut root = tree.get_sequence_mut(tree.root_id()).unwrap();
        root.add_atom(Atom::Char('2'));
        root.add_atom(Atom::Operator(matatree::tree::OperatorKind::Add));
        let fraction_id = root.add_container(ContainerKind::fraction).unwrap();
        root.add_atom(Atom::Operator(matatree::tree::OperatorKind::Sub));
        root.add_atom(Atom::Char('5'));
        fraction_id
    };

    let (numerator, denominator) = match tree.get_container(fraction_id).unwrap().kind() {
        matatree::tree::ContainerKind::Fraction {
            numerator,
            denominator,
        } => (*numerator, *denominator),
        _ => {
            panic!("Expected fraction")
        }
    };
    tree.get_sequence_mut(numerator)
        .unwrap()
        .add_atom(Atom::Char('x'));
    tree.get_sequence_mut(denominator)
        .unwrap()
        .add_atom(Atom::Char('3'));

    let layout = RatatuiLayout::layout_sequence(tree.root(), false, None);
    let mut buf = ratatui::buffer::Buffer::empty(Rect::new(0, 0, 20, 10));

    RatatuiRender::render_layout(
        layout,
        false,
        Rect::new(0, 1, 20, 8),
        &mut buf,
        &RenderContext::none(),
    );

    for (x, y, expected) in [
        (0, 2, "2"),
        (2, 2, "+"),
        (5, 1, "x"),
        (4, 2, "─"),
        (5, 2, "─"),
        (6, 2, "─"),
        (5, 3, "3"),
        (8, 2, "-"),
        (10, 2, "5"),
    ] {
        assert_eq!(buf.cell((x, y)).unwrap().symbol(), expected);
    }
}

#[test]
fn renders_subscript_below_and_superscript_above_the_baseline() {
    let mut subscript_tree = Tree::new();
    let subscript_id = {
        let mut root = subscript_tree
            .get_sequence_mut(subscript_tree.root_id())
            .unwrap();
        root.add_atom(Atom::Char('x'));
        root.add_container(|[sequence]| ContainerKind::sub_script([sequence]))
            .unwrap()
    };
    let subscript_sequence = match subscript_tree.get_container(subscript_id).unwrap().kind() {
        ContainerKind::SubScript { sequence } => *sequence,
        _ => panic!("Expected subscript"),
    };
    subscript_tree
        .get_sequence_mut(subscript_sequence)
        .unwrap()
        .add_atom(Atom::Char('2'));
    let subscript_layout = RatatuiLayout::layout_sequence(subscript_tree.root(), false, None);
    let mut subscript_buf = ratatui::buffer::Buffer::empty(Rect::new(0, 0, 5, 3));
    RatatuiRender::render_layout(
        subscript_layout,
        false,
        Rect::new(0, 0, 5, 3),
        &mut subscript_buf,
        &RenderContext::none(),
    );
    assert_eq!(subscript_buf.cell((0, 0)).unwrap().symbol(), "x");
    assert_eq!(subscript_buf.cell((2, 1)).unwrap().symbol(), "2");

    let mut superscript_tree = Tree::new();
    let superscript_id = {
        let mut root = superscript_tree
            .get_sequence_mut(superscript_tree.root_id())
            .unwrap();
        root.add_atom(Atom::Char('x'));
        root.add_container(|[sequence]| ContainerKind::super_script([sequence]))
            .unwrap()
    };
    let superscript_sequence = match superscript_tree
        .get_container(superscript_id)
        .unwrap()
        .kind()
    {
        ContainerKind::SuperScript { sequence } => *sequence,
        _ => panic!("Expected superscript"),
    };
    superscript_tree
        .get_sequence_mut(superscript_sequence)
        .unwrap()
        .add_atom(Atom::Char('3'));
    let superscript_layout = RatatuiLayout::layout_sequence(superscript_tree.root(), false, None);
    let mut superscript_buf = ratatui::buffer::Buffer::empty(Rect::new(0, 0, 5, 3));
    RatatuiRender::render_layout(
        superscript_layout,
        false,
        Rect::new(0, 0, 5, 3),
        &mut superscript_buf,
        &RenderContext::none(),
    );
    assert_eq!(superscript_buf.cell((0, 1)).unwrap().symbol(), "x");
    assert_eq!(superscript_buf.cell((2, 0)).unwrap().symbol(), "3");
}

#[test]
fn places_cursor_at_text_boundaries() {
    let mut tree = Tree::new();
    {
        let mut root = tree.get_sequence_mut(tree.root_id()).unwrap();
        root.add_atom(Atom::Char('a'));
        root.add_atom(Atom::Char('b'));
        root.add_atom(Atom::Char('c'));
    }

    let mut cursored_tree = CursoredTree::from_tree(tree);
    let layout = RatatuiLayout::layout_sequence(
        cursored_tree.tree().root(),
        false,
        Some(cursored_tree.cursor_ref()),
    );
    assert_eq!(
        layout.cursor_pos,
        Some((matatree::layout::Position { x: 0, y: 0 }, 1))
    );

    for _ in 0..3 {
        cursored_tree.move_right();
    }
    let layout = RatatuiLayout::layout_sequence(
        cursored_tree.tree().root(),
        false,
        Some(cursored_tree.cursor_ref()),
    );
    assert_eq!(
        layout.cursor_pos,
        Some((matatree::layout::Position { x: 3, y: 0 }, 1))
    );
}

#[test]
fn places_cursor_in_a_fraction_after_the_fraction() {
    let mut tree = Tree::new();
    let fraction_id = {
        let mut root = tree.get_sequence_mut(tree.root_id()).unwrap();
        root.add_container(ContainerKind::fraction).unwrap()
    };
    let (numerator, denominator) = match tree.get_container(fraction_id).unwrap().kind() {
        ContainerKind::Fraction {
            numerator,
            denominator,
        } => (*numerator, *denominator),
        _ => panic!("Expected fraction"),
    };
    tree.get_sequence_mut(numerator)
        .unwrap()
        .add_atom(Atom::Char('x'));
    tree.get_sequence_mut(denominator)
        .unwrap()
        .add_atom(Atom::Char('3'));

    let mut cursored_tree = CursoredTree::from_tree(tree);
    for _ in 0..5 {
        cursored_tree.move_right();
    }

    let layout = RatatuiLayout::layout_sequence(
        cursored_tree.tree().root(),
        false,
        Some(cursored_tree.cursor_ref()),
    );
    assert_eq!(
        layout.cursor_pos,
        Some((matatree::layout::Position { x: 4, y: 1 }, 1))
    );
}

#[test]
fn places_cursor_in_subscript_and_superscript_regions() {
    for (kind, expected) in [
        (
            ContainerKind::sub_script
                as fn([matatree::tree::SequenceId; 1_usize]) -> matatree::tree::ContainerKind,
            Some((2, 1, 1)),
        ),
        (
            ContainerKind::super_script
                as fn([matatree::tree::SequenceId; 1_usize]) -> matatree::tree::ContainerKind,
            Some((2, 0, 1)),
        ),
    ] {
        let mut tree = Tree::new();
        let container_id = {
            let mut root = tree.get_sequence_mut(tree.root_id()).unwrap();
            root.add_atom(Atom::Char('x'));
            root.add_container(kind).unwrap()
        };
        let sequence = match tree.get_container(container_id).unwrap().kind() {
            ContainerKind::SubScript { sequence } | ContainerKind::SuperScript { sequence } => {
                *sequence
            }
            _ => panic!("Expected script"),
        };
        tree.get_sequence_mut(sequence)
            .unwrap()
            .add_atom(Atom::Char('2'));

        let mut cursored_tree = CursoredTree::from_tree(tree);
        cursored_tree.move_right();
        cursored_tree.move_right();

        let layout = RatatuiLayout::layout_sequence(
            cursored_tree.tree().root(),
            false,
            Some(cursored_tree.cursor_ref()),
        );
        assert_eq!(
            layout.cursor_pos,
            expected.map(|(x, y, h)| (matatree::layout::Position { x, y }, h))
        );
    }
}
