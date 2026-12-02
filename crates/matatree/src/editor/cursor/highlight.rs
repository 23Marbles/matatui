use crate::{
    editor::cursor::ChildIdx,
    tree::{ContainerId, SequenceId},
};

#[derive(Debug, Clone, PartialEq)]
/// The highlight path of a tree
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct HighlightPath {
    anchor_pos: ChildIdx,
    path: Vec<(ContainerId, SequenceId)>,
}

impl HighlightPath {
    pub fn from_anchor_pos(anchor_pos: ChildIdx) -> Self {
        Self {
            anchor_pos,
            path: Vec::new(),
        }
    }
}
