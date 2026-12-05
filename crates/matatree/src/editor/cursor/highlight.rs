use crate::{
    editor::cursor::ChildIdx,
    tree::{ContainerId, SequenceId, SequenceRef},
};

#[derive(Debug, Clone, PartialEq)]
/// The highlight path of a tree
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct HighlightPath {
    anchor_pos: ChildIdx,
    path: Vec<(ContainerId, SequenceId)>,
}

pub enum AscensionError {
    AlreadyTopLevel,
}

impl HighlightPath {
    pub fn from_anchor_pos(anchor_pos: ChildIdx) -> Self {
        Self {
            anchor_pos,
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
}
