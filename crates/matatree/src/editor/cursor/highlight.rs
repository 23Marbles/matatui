use std::{
    cmp::{max, min},
    ops::Range,
};

use crate::{
    editor::cursor::{Cursor, CursorPos},
    tree::{ChildRef, ContainerId, SequenceId, SequenceRef},
};

#[derive(Debug, Clone, PartialEq)]
/// The highlight path of a tree
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct HighlightPath {
    anchor_idx: usize,
    path: Vec<(ContainerId, SequenceId)>,
}

pub enum AscensionError {
    AlreadyTopLevel,
}

impl HighlightPath {
    pub fn from_anchor_pos(anchor_idx: usize) -> Self {
        Self {
            anchor_idx,
            path: Vec::new(),
        }
    }

    pub fn try_descend(&mut self, container_id: ContainerId) -> Option<SequenceId> {
        self.path
            .pop_if(|(c, _)| *c == container_id)
            .map(|(_, id)| id)
    }

    pub fn ascend(&mut self, sequence_ref: SequenceRef<'_>) -> Result<(), AscensionError> {
        let parent_id = sequence_ref
            .parent_id()
            .ok_or(AscensionError::AlreadyTopLevel)?;

        self.path.push((parent_id, sequence_ref.id()));

        Ok(())
    }

    /// This assumes that `sequence_id` is a child of `parent_id`
    pub(super) fn ascend_raw(&mut self, sequence_id: SequenceId, parent_id: ContainerId) {
        self.path.push((parent_id, sequence_id));
    }

    pub fn highlight_range(
        &self,
        sequence_ref: &SequenceRef<'_>,
        cursor_pos: CursorPos,
    ) -> Option<Range<usize>> {
        if cursor_pos.sequence_id != sequence_ref.id() {
            return None;
        };

        let child_index = cursor_pos.child_index;

        match self.path.last() {
            Some((container_id, _)) => {
                if sequence_ref
                    .tree()
                    .get_container(*container_id)
                    .unwrap()
                    .parent()
                    .id()
                    != cursor_pos.sequence_id
                {
                    return None;
                };

                let container_pos = sequence_ref
                    .children()
                    .into_iter()
                    .position(|child| {
                        matches!(
                            child,
                            ChildRef::Container(container_ref)
                                if container_ref.id() == *container_id
                        )
                    })
                    .expect("Container should be a child of the idx");

                let idx = child_index;

                if container_pos < idx {
                    Some(container_pos..idx)
                } else {
                    Some(idx..container_pos + 1)
                }
            }
            None => {
                let a = self.anchor_idx;
                let b = child_index;

                Some(min(a, b)..max(a, b))
            }
        }
    }
}

impl Cursor {
    pub fn highlight_range(&self, sequence_ref: &SequenceRef<'_>) -> Option<Range<usize>> {
        self.highlight
            .as_ref()?
            .highlight_range(sequence_ref, self.pos())
    }

    pub fn take_highlight_range(&mut self, sequence_ref: &SequenceRef<'_>) -> Option<Range<usize>> {
        let res = self
            .highlight
            .as_ref()?
            .highlight_range(sequence_ref, self.pos());

        self.highlight = None;

        res
    }
}
