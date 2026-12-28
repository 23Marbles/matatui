use std::ops::Neg;

use crate::value::{ApproxNumber, ComplexNumber, Interval, RationalNumber, Value};

macro_rules! impl_unary_op {
    (
        $trait:ident,
        $method:ident,
        $type:ty,
        $body:expr
    ) => {
        impl $trait for $type {
            type Output = Self;

            fn $method(self) -> Self::Output {
                ($body)(self)
            }
        }
    };
}

impl_unary_op!(
    Neg,
    neg,
    RationalNumber,
    |r: RationalNumber| RationalNumber(-r.0)
);
impl_unary_op!(Neg, neg, Interval, |i: Interval| Interval {
    lower: super::Bound {
        value: -i.upper.value,
        inclusive: i.upper.inclusive,
    },
    upper: super::Bound {
        value: -i.lower.value,
        inclusive: i.lower.inclusive,
    },
});
impl_unary_op!(Neg, neg, ApproxNumber, |n: ApproxNumber| match n {
    ApproxNumber::SingleBound(interval) => ApproxNumber::SingleBound(-interval),
    ApproxNumber::Disjoint(intervals) => {
        ApproxNumber::Disjoint(intervals.into_iter().map(Neg::neg).rev().collect())
    }
});
impl_unary_op!(Neg, neg, ComplexNumber, |c: ComplexNumber| ComplexNumber {
    real: -c.real,
    imaginary: -c.imaginary,
});

impl Neg for Value {
    type Output = Self;

    fn neg(self) -> Self::Output {
        match self {
            Value::Rational(r) => Self::Rational(-r),
            Value::ApproximateNumber(a) => Self::ApproximateNumber(-a),
            Value::Complex(c) => Self::Complex(-c),
        }
    }
}
