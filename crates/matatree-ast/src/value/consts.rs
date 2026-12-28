use num_bigint::BigInt;
use num_rational::BigRational;

use crate::{value::Value, variable::VariableIdent};

macro_rules! big_rational {
    ($numer:literal / $denom:literal) => {
        BigRational::new_raw(BigInt::new_const($numer), BigInt::new_const($denom))
    };
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Constant {
    Pi,
}

impl Constant {
    pub fn ident(&self) -> VariableIdent {
        match self {
            Constant::Pi => VariableIdent::new_char('π'),
        }
    }

    pub fn to_value(&self) -> Value {
        match self {
            Constant::Pi => Value::ApproximateNumber(super::ApproxNumber {
                lower_bound: big_rational!(1480524883 / 340262731),
                upper_bound: big_rational!(1068966896 / 471265707),
            }),
        }
    }
}
