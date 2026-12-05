mod highlight;
mod movement;

#[cfg(test)]
mod tests;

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

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum ChildIdx {
    Start,
    Item { child_idx: usize, text_idx: TextIdx },
}

impl ChildIdx {
    pub fn idx(&self) -> Option<usize> {
        match self {
            ChildIdx::Start => None,
            ChildIdx::Item { child_idx, .. } => Some(*child_idx),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum TextIdx {
    None,
    Idx(usize),
}

impl PartialOrd<usize> for TextIdx {
    fn partial_cmp(&self, other: &usize) -> Option<std::cmp::Ordering> {
        match self {
            TextIdx::None => Some(std::cmp::Ordering::Less),
            TextIdx::Idx(i) => Some(i.cmp(other)),
        }
    }
}

impl PartialEq<usize> for TextIdx {
    fn eq(&self, other: &usize) -> bool {
        matches!(self, TextIdx::Idx(i) if i == other)
    }
}

impl TextIdx {
    pub fn idx(&self) -> Option<usize> {
        match self {
            TextIdx::None => None,
            TextIdx::Idx(idx) => Some(*idx),
        }
    }
}

impl From<Option<usize>> for TextIdx {
    fn from(value: Option<usize>) -> Self {
        match value {
            Some(idx) => TextIdx::Idx(idx),
            None => TextIdx::None,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct CursorPos {
    sequence_id: SequenceId,

    child_index: ChildIdx,
}

#[derive(Debug, Clone, PartialEq)]
/// The cursor which edits a `Tree`
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Cursor {
    sequence_id: SequenceId,

    child_index: ChildIdx,

    highlight: Option<HighlightPath>,
}

impl Cursor {
    pub fn new(tree: &Tree) -> Self {
        Self {
            sequence_id: tree.root_id(),
            child_index: ChildIdx::Start,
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

    fn with_index(self, child_index: ChildIdx) -> Self {
        Self {
            child_index,
            ..self
        }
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

    pub(crate) fn new_raw(sequence_id: SequenceId, child_index: ChildIdx) -> Self {
        Self {
            sequence_id,
            child_index,
            highlight: None,
        }
    }

    pub fn sequence_id(&self) -> SequenceId {
        self.sequence_id
    }

    pub fn child_index(&self) -> ChildIdx {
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

        self.move_right();
    }

    pub fn selection_move_left(&mut self) {
        if self.cursor.highlight.is_none() {
            self.cursor.highlight = Some(HighlightPath::from_anchor_pos(self.cursor.child_index))
        }

        self.move_left();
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

        self.jump_right();
    }

    pub fn selection_jump_left(&mut self) {
        if self.cursor.highlight.is_none() {
            self.cursor.highlight = Some(HighlightPath::from_anchor_pos(self.cursor.child_index))
        }

        self.jump_left();
    }
}
