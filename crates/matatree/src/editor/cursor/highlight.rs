use crate::tree::{ContainerId, SequenceId};

#[derive(Debug, Clone, PartialEq)]
/// The highlight path of a tree
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct HighlightPath {
    anchor_pos: Option<(usize, Option<usize>)>,
    path: Vec<(ContainerId, SequenceId)>,
}
