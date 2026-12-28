use std::collections::HashMap;

use crate::{
    mapping::MappingError, node::node_view::AstTree, value::Value, variable::VariableIdent,
};

#[derive(Debug, thiserror::Error, PartialEq, Eq, Clone, Hash)]
pub enum SolutionError {
    #[error("The summation bounds were indeterminate")]
    ApproximateSummationBounds,
    #[error("The product bounds were indeterminate")]
    ApproximateProductBounds,
    #[error(transparent)]
    MappingError(#[from] MappingError),
}

impl AstTree<'_> {
    /// Disallows approximates, will error on these values
    pub fn evaluate_strict(
        &self,
        mapping: HashMap<VariableIdent, Value>,
    ) -> Result<Value, SolutionError> {
        let _ = mapping;

        todo!("Implement solving")
    }

    pub fn evaluate(&self, mapping: HashMap<VariableIdent, Value>) -> Result<Value, SolutionError> {
        let _ = mapping;

        todo!("Implement solving")
    }
}
