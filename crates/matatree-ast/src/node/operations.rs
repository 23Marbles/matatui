use std::ops::{AddAssign, MulAssign};

use num_bigint::BigInt;
use num_traits::ConstZero;

use crate::{
    mapping::MappingRef,
    node::{AstExpressionNode, solver::SolutionError},
    value::{RationalNumber, Value},
    variable::VariableIdent,
};

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Operation {
    Sum {
        variable_definition: VariableIdent,
        from: Box<AstExpressionNode>,
        to: Box<AstExpressionNode>,
        node: Box<AstExpressionNode>,
    },
    Product {
        variable_definition: VariableIdent,
        from: Box<AstExpressionNode>,
        to: Box<AstExpressionNode>,
        node: Box<AstExpressionNode>,
    },
    Negation(Box<AstExpressionNode>),
    Addition(Vec<AstExpressionNode>),
    Multiplication(Vec<AstExpressionNode>),
    Division {
        numerator: Box<AstExpressionNode>,
        denominator: Box<AstExpressionNode>,
    },
    Subtraction {
        lhs: Box<AstExpressionNode>,
        rhs: Box<AstExpressionNode>,
    },
}

impl Operation {
    pub fn evaluate(&self, mapping: &MappingRef<'_>) -> Result<Value, SolutionError> {
        fn big_op(
            variable_definition: &VariableIdent,
            from: &AstExpressionNode,
            to: &AstExpressionNode,
            node: &AstExpressionNode,
            mapping: &MappingRef<'_>,
            repeated_func: fn(&mut Value, Value),
        ) -> Result<Value, SolutionError> {
            let (Value::Rational(from), Value::Rational(to)) =
                (from.evaluate(mapping)?, to.evaluate(mapping)?)
            else {
                return Err(SolutionError::ApproximateSummationBounds);
            };

            let (from_int, to_int) = if !from.is_integer() || !to.is_integer() {
                (from.ceil().to_integer(), to.floor().to_integer())
            } else {
                (from.to_integer(), to.to_integer())
            };

            if from_int > to_int {
                return Ok(Value::Rational(RationalNumber::ZERO));
            }

            let mut i = from_int;

            let mut mapping = mapping.descend();

            let mut i_value = mapping.with_temp_mapping(
                variable_definition.clone(),
                Value::Rational(RationalNumber::from(i.clone())),
            )?;

            let mut sum = node.evaluate(i_value.mapping_ref())?;

            while i <= to_int {
                i += BigInt::ONE;
                i_value.assign_value(Value::Rational(RationalNumber::from(i.clone())));

                repeated_func(&mut sum, node.evaluate(i_value.mapping_ref())?);
            }

            Ok(sum)
        }

        match self {
            Operation::Sum {
                variable_definition,
                from,
                to,
                node,
            } => big_op(
                variable_definition,
                from,
                to,
                node,
                mapping,
                Value::add_assign,
            ),
            Operation::Product {
                variable_definition,
                from,
                to,
                node,
            } => big_op(
                variable_definition,
                from,
                to,
                node,
                mapping,
                Value::mul_assign,
            ),
            Operation::Negation(ast_node) => d,
            Operation::Addition(ast_nodes) => todo!(),
            Operation::Multiplication(ast_nodes) => todo!(),
            Operation::Division {
                numerator,
                denominator,
            } => todo!(),
            Operation::Subtraction { lhs, rhs } => todo!(),
        }
    }
}

pub enum OperationOrder {
    Before,
    After,
    SameTime,
}

#[derive(PartialEq, Eq, PartialOrd, Ord)]
#[non_exhaustive]
pub enum OperationKind {
    Multiplication,
    Division,
    Summation,
    Subtraction,
}

impl OperationKind {
    /// When self should be evaluated in reference to other
    pub fn order(&self, other: Self) -> OperationOrder {
        match (self, other) {
            (
                OperationKind::Subtraction | OperationKind::Summation,
                OperationKind::Division | OperationKind::Multiplication,
            ) => OperationOrder::After,
            (
                OperationKind::Division | OperationKind::Multiplication,
                OperationKind::Division | OperationKind::Multiplication,
            )
            | (
                OperationKind::Subtraction | OperationKind::Summation,
                OperationKind::Subtraction | OperationKind::Summation,
            ) => OperationOrder::SameTime,
            (
                OperationKind::Division | OperationKind::Multiplication,
                OperationKind::Subtraction | OperationKind::Summation,
            ) => OperationOrder::After,
        }
    }
}

impl Operation {
    pub fn operation_kind(&self) -> OperationKind {
        match self {
            Operation::Sum { .. } => OperationKind::Summation,
            Operation::Product { .. } => OperationKind::Multiplication,
            Operation::Division { .. } => OperationKind::Division,
            Operation::Subtraction { .. } => OperationKind::Subtraction,
        }
    }

    /// When self should be evaluated in reference to other
    pub fn operation_order(&self, other: &Self) -> OperationOrder {
        self.operation_kind().order(other.operation_kind())
    }
}
