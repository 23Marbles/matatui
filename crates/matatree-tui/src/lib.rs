pub(crate) mod layout;
pub(crate) mod render;

use std::iter;

use bitflags::bitflags_match;
use matatree::{
    editor::{
        CursoredTree, Editor,
        event::{
            CharInsertOptions, CursorDirection, CursorModifiers, Event as MatatreeEvent, InsertItem,
        },
    },
    layout::{LayoutEngine, MeasurementResult},
    render::Renderer,
    tree::Tree,
};
use ratatui::{
    buffer::Buffer,
    crossterm::event::{Event, KeyCode, KeyModifiers},
    layout::{Rect, Size},
};

use crate::{layout::RatatuiLayout, render::RatatuiRender};

fn visual_width(layout: &matatree::layout::MeasurementResult<RatatuiLayout>) -> u16 {
    let cursor_width = layout
        .cursor_pos
        .map_or(0, |(matatree::layout::Position { x, .. }, _)| {
            x.saturating_add(1).max(0) as u16
        });
    (layout.measurement.width.unsigned_abs() as u16).max(cursor_width)
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct EditorWidget {
    layout: MeasurementResult<RatatuiLayout>,
    x_offset: u16,
    y_offset: u16,
}

impl From<&RatatuiEditor> for EditorWidget {
    fn from(value: &RatatuiEditor) -> Self {
        Self {
            layout: value.tree.layout(),
            x_offset: value.x_offset,
            y_offset: value.y_offset,
        }
    }
}

#[derive(Debug, Clone)]
pub struct RatatuiEditor {
    tree: matatree::editor::CursoredTree,

    pub x_offset: u16,
    pub y_offset: u16,
}

/// Trees
impl RatatuiEditor {
    pub fn cursored_tree(&self) -> &matatree::editor::CursoredTree {
        &self.tree
    }

    pub fn cursored_tree_mut(&mut self) -> &mut matatree::editor::CursoredTree {
        &mut self.tree
    }

    pub fn from_tree(tree: CursoredTree) -> Self {
        Self {
            tree,
            x_offset: 0,
            y_offset: 0,
        }
    }
}

mod movement {
    use matatree::{editor::Editor, layout::MeasurementResult};

    use crate::{EditorWidget, RatatuiEditor, layout::RatatuiLayout, visual_width};

    /// Offsets
    impl RatatuiEditor {
        pub fn move_left(&mut self) {
            let layout = self.tree.layout();
            let width = visual_width(&layout);

            let new_x_offset = self.x_offset.saturating_add(1);

            if new_x_offset <= width {
                self.x_offset = new_x_offset
            }
        }

        pub fn move_right(&mut self) {
            self.x_offset = self.x_offset.saturating_sub(1);
        }

        pub fn move_up(&mut self) {
            let layout: MeasurementResult<RatatuiLayout> = self.tree.layout();
            let height = layout.measurement.height() as u16;

            let new_y_offset = self.y_offset.saturating_add(1);

            if new_y_offset <= height {
                self.y_offset = new_y_offset
            }
        }

        pub fn move_down(&mut self) {
            self.y_offset = self.y_offset.saturating_sub(1);
        }
    }

    impl EditorWidget {
        pub fn move_left(&mut self) {
            let width = visual_width(&self.layout);

            let new_x_offset = self.x_offset.saturating_add(1);

            if new_x_offset <= width {
                self.x_offset = new_x_offset
            }
        }

        pub fn move_right(&mut self) {
            self.x_offset = self.x_offset.saturating_sub(1);
        }

        pub fn move_up(&mut self) {
            let height = self.layout.measurement.height() as u16;

            let new_y_offset = self.y_offset.saturating_add(1);

            if new_y_offset <= height {
                self.y_offset = new_y_offset
            }
        }

        pub fn move_down(&mut self) {
            self.y_offset = self.y_offset.saturating_sub(1);
        }
    }
}

/// Rendering
impl RatatuiEditor {
    pub fn snapshot(&self) -> EditorWidget {
        EditorWidget {
            layout: RatatuiLayout::layout_sequence(self.tree().root(), false, None),
            x_offset: self.x_offset,
            y_offset: self.y_offset,
        }
    }
}

impl Editor for RatatuiEditor {
    type Event = Event;

    fn tree(&self) -> &Tree {
        self.tree.tree()
    }

    fn layout<E: matatree::layout::LayoutEngine>(&self) -> matatree::layout::MeasurementResult<E> {
        self.tree.layout()
    }

    fn handle_event(&mut self, event: Self::Event) {
        let event = match event {
            Event::Key(key_event) if !key_event.is_release() => match key_event.code {
                KeyCode::Left => MatatreeEvent::MoveCursorLogical {
                    direction: CursorDirection::Left,
                    modifiers: bitflags_match!(key_event.modifiers, {
                        KeyModifiers::CONTROL | KeyModifiers::SHIFT => CursorModifiers::JUMP | CursorModifiers::SELECT,
                        KeyModifiers::SHIFT =>  CursorModifiers::SELECT,
                        KeyModifiers::CONTROL => CursorModifiers::JUMP,
                        _ => CursorModifiers::empty(),
                    }),
                },
                KeyCode::Right => MatatreeEvent::MoveCursorLogical {
                    direction: CursorDirection::Right,
                    modifiers: bitflags_match!(key_event.modifiers, {
                        KeyModifiers::CONTROL | KeyModifiers::SHIFT => CursorModifiers::JUMP | CursorModifiers::SELECT,
                        KeyModifiers::SHIFT =>  CursorModifiers::SELECT,
                        KeyModifiers::CONTROL => CursorModifiers::JUMP,
                        _ => CursorModifiers::empty(),
                    }),
                },
                KeyCode::Backspace => MatatreeEvent::Backspace,
                KeyCode::Char('/') => MatatreeEvent::Insert(InsertItem::Fraction),
                KeyCode::Char('_') => MatatreeEvent::Insert(InsertItem::SubScript),
                KeyCode::Char('^') => MatatreeEvent::Insert(InsertItem::SuperScript),
                KeyCode::Char(ch) => MatatreeEvent::Insert(InsertItem::Char(ch)),
                KeyCode::Delete => MatatreeEvent::Delete,
                _ => return,
            },
            _ => return,
        };

        self.tree
            .handle_event_with_char_opt(event, CharInsertOptions::IMPLICIT_OPERATORS);
    }
}

impl ratatui::widgets::Widget for &'_ RatatuiEditor {
    fn render(self, area: Rect, buf: &mut ratatui::prelude::Buffer) {
        EditorWidget::from(self).render(area, buf);
    }
}

impl ratatui::widgets::Widget for EditorWidget {
    fn render(self, area: ratatui::prelude::Rect, buf: &mut ratatui::prelude::Buffer) {
        let size = Size::new(
            visual_width(&self.layout),
            self.layout.measurement.height() as u16,
        );

        if (self.x_offset == 0 && size.width <= area.width)
            && self.y_offset == 0
            && size.height <= area.height
        {
            RatatuiRender::render_layout(
                self.layout,
                false,
                area,
                buf,
                &matatree::render::RenderContext::none(),
            );

            return;
        }

        let draw_rect = Rect::from(size);

        let mut render_buf = Buffer::empty(draw_rect);

        RatatuiRender::render_layout(
            self.layout,
            false,
            render_buf.area,
            &mut render_buf,
            &matatree::render::RenderContext::none(),
        );

        let x_draw_range = iter::zip(self.x_offset..draw_rect.right(), area.left()..area.right());
        let y_draw_range: Vec<_> =
            iter::zip(self.y_offset..draw_rect.bottom(), area.top()..area.bottom()).collect();

        for (x_inner, x_outer) in x_draw_range {
            for (y_inner, y_outer) in &y_draw_range {
                if let Some(inner) = render_buf.cell((x_inner, *y_inner))
                    && let Some(outer) = buf.cell_mut((x_outer, *y_outer))
                {
                    outer.clone_from(inner);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use matatree::tree::{Atom, Tree};

    use crate::render::constants::CURSOR_COLOUR;

    use super::*;

    #[test]
    fn negative_x_offset_preserves_viewport_clipping() {
        let mut tree = Tree::new();
        {
            let mut root = tree.get_sequence_mut(tree.root_id()).unwrap();
            for ch in "abcdef".chars() {
                root.add_atom(Atom::Char(ch));
            }
        }
        let editor = RatatuiEditor {
            tree: CursoredTree::from_tree(tree),
            x_offset: 2,
            y_offset: 0,
        };
        let mut buf = ratatui::buffer::Buffer::empty(Rect::new(0, 0, 10, 5));

        <&RatatuiEditor as ratatui::widgets::Widget>::render(
            &editor,
            Rect::new(4, 0, 3, 5),
            &mut buf,
        );

        assert_eq!(buf.cell((3, 0)).unwrap().symbol(), " ");
        assert_eq!(buf.cell((4, 0)).unwrap().symbol(), "c");
        assert_eq!(buf.cell((5, 0)).unwrap().symbol(), "d");
        assert_eq!(buf.cell((6, 0)).unwrap().symbol(), "e");
        assert_eq!(buf.cell((7, 0)).unwrap().symbol(), " ");
    }

    #[test]
    fn visual_scroll_can_move_content_completely_offscreen() {
        let mut tree = Tree::new();
        {
            let mut root = tree.get_sequence_mut(tree.root_id()).unwrap();
            for ch in "abc".chars() {
                root.add_atom(Atom::Char(ch));
            }
        }

        let mut editor = RatatuiEditor::from_tree(CursoredTree::from_tree(tree));
        for _ in 0..3 {
            editor.cursored_tree_mut().move_right();
        }
        for _ in 0..3 {
            editor.move_left();
        }

        assert_eq!(editor.x_offset, 3);

        let mut buf = ratatui::buffer::Buffer::empty(Rect::new(0, 0, 10, 5));
        <&RatatuiEditor as ratatui::widgets::Widget>::render(
            &editor,
            Rect::new(4, 0, 3, 5),
            &mut buf,
        );
        assert_eq!(buf.cell((4, 0)).unwrap().bg, CURSOR_COLOUR);

        editor.move_left();
        assert_eq!(editor.x_offset, 4);

        let mut buf = ratatui::buffer::Buffer::empty(Rect::new(0, 0, 10, 5));
        <&RatatuiEditor as ratatui::widgets::Widget>::render(
            &editor,
            Rect::new(4, 0, 3, 5),
            &mut buf,
        );

        for x in 4..7 {
            assert_eq!(buf.cell((x, 0)).unwrap().symbol(), " ");
            assert_ne!(buf.cell((x, 0)).unwrap().bg, CURSOR_COLOUR);
        }

        editor.move_left();
        assert_eq!(editor.x_offset, 4);
    }
}
