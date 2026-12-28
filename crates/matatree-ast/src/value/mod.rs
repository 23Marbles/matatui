use std::ops::{Deref, DerefMut};

use num_bigint::BigInt;
use num_rational::BigRational;

mod binop;
pub mod consts;
mod num_impl;
mod unary_op;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Value {
    Rational(RationalNumber),
    ApproximateNumber(ApproxNumber),
    Complex(ComplexNumber),
    #[cfg(feature = "approx-complex")]
    ApproximateComplex(ApproxComplex),
}

#[cfg(feature = "approx-complex")]
pub struct ApproxComplex {
    real: ApproxNumber,
    imaginary: ApproxNumber,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ComplexNumber {
    real: RationalNumber,
    imaginary: RationalNumber,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
struct Bound {
    value: RationalNumber,
    inclusive: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
struct Interval {
    lower: Bound,
    upper: Bound,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
/// Use error intervals to display this number
pub enum ApproxNumber {
    SingleBound(Interval),
    Disjoint(Vec<Interval>),
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
#[repr(transparent)]
pub struct RationalNumber(pub BigRational);

impl From<BigInt> for RationalNumber {
    fn from(value: BigInt) -> Self {
        RationalNumber(BigRational::from_integer(value))
    }
}

impl DerefMut for RationalNumber {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

impl Deref for RationalNumber {
    type Target = BigRational;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
