pub mod cursor;
pub mod event;

use crate::{
    editor::{
        cursor::Cursor,
        event::{CharInsertOptions, CursorModifiers},
    },
    layout::{LayoutEngine, MeasurementResult},
    render::{RenderContext, Renderer},
    tree::{SequenceMut, SequenceRef, Tree},
};

pub trait Editor {
    type Event;

    fn tree(&self) -> &Tree;

    fn layout<E: LayoutEngine>(&self) -> MeasurementResult<E>;

    fn render<R: Renderer<E>, E: LayoutEngine>(&self, area: R::Rect, canvas: &mut R::Canvas) {
        R::render_layout(self.layout(), false, area, canvas, &RenderContext::none());
    }
    fn render_with_ctx<R: Renderer<E>, E: LayoutEngine>(
        &self,
        area: R::Rect,
        canvas: &mut R::Canvas,
        ctx: impl FnOnce(&Self) -> RenderContext<'_>,
    ) {
        R::render_layout(self.layout(), false, area, canvas, &ctx(self));
    }

    fn handle_event(&mut self, event: Self::Event);
}

#[derive(Debug, Clone)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct CursoredTree {
    tree: Tree,

    cursor: Cursor,
}

impl CursoredTree {
    pub fn clear(&mut self) {
        self.tree.clear();

        self.cursor = Cursor::new(self.tree());
    }

    pub fn cursor_ref(&self) -> &Cursor {
        &self.cursor
    }

    pub fn sequence_at_cursor<'a>(&'a self) -> SequenceRef<'a> {
        self.tree.get_sequence(self.cursor.sequence_id()).unwrap()
    }

    pub fn mut_sequence_at_cursor<'a>(&'a mut self) -> SequenceMut<'a> {
        self.tree
            .get_sequence_mut(self.cursor.sequence_id())
            .unwrap()
    }

    pub fn tree_mut(&mut self) -> &mut Tree {
        &mut self.tree
    }

    pub fn from_tree(tree: Tree) -> Self {
        Self {
            cursor: Cursor::new(&tree),
            tree,
        }
    }

    pub fn handle_event_with_char_opt(
        &mut self,
        event: event::Event,
        char_insertion_options: CharInsertOptions,
    ) {
        match event {
            event::Event::MoveCursorLogical {
                direction,
                modifiers,
            } => match direction {
                event::CursorDirection::Left => match (
                    modifiers.contains(CursorModifiers::JUMP),
                    modifiers.contains(CursorModifiers::SELECT),
                ) {
                    (true, true) => self.selection_jump_left(),
                    (true, false) => self.jump_left(),
                    (false, true) => self.selection_move_left(),
                    (false, false) => self.move_left(),
                },
                event::CursorDirection::Right => match (
                    modifiers.contains(CursorModifiers::JUMP),
                    modifiers.contains(CursorModifiers::SELECT),
                ) {
                    (true, true) => self.selection_jump_right(),
                    (true, false) => self.jump_right(),
                    (false, true) => self.selection_move_right(),
                    (false, false) => self.move_right(),
                },
            },
            event => {
                let (tree, cursor) = (&mut self.tree, &mut self.cursor);
                let sequence = tree
                    .get_sequence_mut(cursor.sequence_id())
                    .expect("the cursor should always point to a valid sequence id");

                let event = if let Some(container) = sequence.into_parent_mut() {
                    container.handle_event(event, cursor)
                } else {
                    Some(event)
                };

                if let Some(event) = event {
                    let mut sequence = tree.get_sequence_mut(cursor.sequence_id()).unwrap();

                    sequence.handle_event(event, char_insertion_options, cursor);
                }
            }
        }
    }
}

impl Default for CursoredTree {
    fn default() -> Self {
        let tree = Tree::default();

        Self {
            cursor: Cursor::new(&tree),
            tree: Default::default(),
        }
    }
}

impl Editor for CursoredTree {
    type Event = event::Event;

    fn tree(&self) -> &Tree {
        &self.tree
    }

    fn layout<E: LayoutEngine>(&self) -> MeasurementResult<E> {
        E::layout_sequence(self.tree.root(), false, Some(&self.cursor))
    }

    fn handle_event(&mut self, event: Self::Event) {
        self.handle_event_with_char_opt(event, CharInsertOptions::empty());
    }
}
