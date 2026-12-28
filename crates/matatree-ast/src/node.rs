use crate::{
    mapping::MappingRef,
    node::{operations::Operation, solver::SolutionError},
    value::Value,
};

pub mod node_view;
pub mod operations;
pub mod simplify;
pub mod solver;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum AstExpressionNode {
    Operation(Operation),
    Value(Value),
}

impl AstExpressionNode {
    pub fn evaluate(&self, mapping: &MappingRef<'_>) -> Result<Value, SolutionError> {
        match self {
            AstExpressionNode::Operation(operation) => operation.evaluate(mapping),
            AstExpressionNode::Value(value) => Ok(value.clone()),
        }
    }
}
