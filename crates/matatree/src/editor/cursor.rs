mod highlight;
pub(crate) mod movement;

use crate::{
    editor::{CursoredTree, cursor::highlight::HighlightPath},
    tree::{SequenceId, Tree},
};

pub trait CursorControl {
    /// Move the input cursor to the left. This function should respect the current highlight path state
    fn move_left(&self, cursor: Cursor) -> Option<Cursor>;
    /// Move the input cursor to the right. This function should respect the current highlight path state
    fn move_right(&self, cursor: Cursor) -> Option<Cursor>;
    /// Jump the input cursor to the left, jumping to the end or start of elements.
    /// This function should respect the current highlight path state
    fn jump_left(&self, cursor: Cursor) -> Option<Cursor>;
    /// Jump the input cursor to the right, jumping to the end or start of elements.
    /// This function should respect the current highlight path state
    fn jump_right(&self, cursor: Cursor) -> Option<Cursor>;

    /// Get the leftmost cursor position
    fn leftmost_cursor(&self) -> CursorPos;

    /// Get the rightmost cursor position
    fn rightmost_cursor(&self) -> CursorPos;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct CursorPos {
    pub sequence_id: SequenceId,

    pub child_index: usize,
}

#[derive(Debug, Clone, PartialEq)]
/// The cursor which edits a `Tree`
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Cursor {
    sequence_id: SequenceId,

    pub(crate) child_index: usize,

    pub(crate) highlight: Option<HighlightPath>,
}

impl Cursor {
    pub fn new(tree: &Tree) -> Self {
        Self {
            sequence_id: tree.root_id(),
            child_index: 0,
            highlight: None,
        }
    }

    pub fn pos(&self) -> CursorPos {
        CursorPos {
            sequence_id: self.sequence_id,
            child_index: self.child_index,
        }
    }

    fn with_pos(self, cursor_pos: CursorPos) -> Self {
        Self {
            sequence_id: cursor_pos.sequence_id,
            child_index: cursor_pos.child_index,
            ..self
        }
    }

    pub fn set_pos(&mut self, cursor_pos: CursorPos) {
        self.sequence_id = cursor_pos.sequence_id;
        self.child_index = cursor_pos.child_index;
    }

    pub fn with_index(self, child_index: usize) -> Self {
        Self {
            child_index,
            ..self
        }
    }

    pub fn set_index(&mut self, child_index: usize) {
        self.child_index = child_index
    }

    pub fn from_parts(cursor_pos: CursorPos, highlight: Option<HighlightPath>) -> Self {
        let CursorPos {
            sequence_id,
            child_index,
        } = cursor_pos;

        Self {
            sequence_id,
            child_index,
            highlight,
        }
    }

    pub fn sequence_id(&self) -> SequenceId {
        self.sequence_id
    }

    pub fn child_index(&self) -> usize {
        self.child_index
    }
}

impl CursoredTree {
    pub fn move_left(&mut self) {
        self.cursor.highlight = None;

        if let Some(c) = self.sequence_at_cursor().move_left(self.cursor.clone()) {
            self.cursor = c
        };
    }

    pub fn move_right(&mut self) {
        self.cursor.highlight = None;

        if let Some(c) = self.sequence_at_cursor().move_right(self.cursor.clone()) {
            self.cursor = c
        };
    }

    pub fn selection_move_right(&mut self) {
        if self.cursor.highlight.is_none() {
            self.cursor.highlight = Some(HighlightPath::from_anchor_pos(self.cursor.child_index))
        }

        if let Some(c) = self.sequence_at_cursor().move_right(self.cursor.clone()) {
            self.cursor = c
        };
    }

    pub fn selection_move_left(&mut self) {
        if self.cursor.highlight.is_none() {
            self.cursor.highlight = Some(HighlightPath::from_anchor_pos(self.cursor.child_index))
        }

        if let Some(c) = self.sequence_at_cursor().move_left(self.cursor.clone()) {
            self.cursor = c
        };
    }

    pub fn jump_left(&mut self) {
        self.cursor.highlight = None;

        if let Some(c) = self.sequence_at_cursor().jump_left(self.cursor.clone()) {
            self.cursor = c
        };
    }

    pub fn jump_right(&mut self) {
        self.cursor.highlight = None;

        if let Some(c) = self.sequence_at_cursor().jump_right(self.cursor.clone()) {
            self.cursor = c
        };
    }

    pub fn selection_jump_right(&mut self) {
        if self.cursor.highlight.is_none() {
            self.cursor.highlight = Some(HighlightPath::from_anchor_pos(self.cursor.child_index))
        }

        if let Some(c) = self.sequence_at_cursor().jump_right(self.cursor.clone()) {
            self.cursor = c
        };
    }

    pub fn selection_jump_left(&mut self) {
        if self.cursor.highlight.is_none() {
            self.cursor.highlight = Some(HighlightPath::from_anchor_pos(self.cursor.child_index))
        }

        if let Some(c) = self.sequence_at_cursor().jump_left(self.cursor.clone()) {
            self.cursor = c
        };
    }
}
