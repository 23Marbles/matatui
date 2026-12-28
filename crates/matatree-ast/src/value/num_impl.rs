use num_rational::BigRational;
use num_traits::{ConstOne, ConstZero, Num, One, Zero};

use crate::value::RationalNumber;

impl Num for RationalNumber {
    type FromStrRadixErr = <BigRational as Num>::FromStrRadixErr;

    fn from_str_radix(str: &str, radix: u32) -> Result<Self, Self::FromStrRadixErr> {
        Ok(Self(BigRational::from_str_radix(str, radix)?))
    }
}

impl ConstOne for RationalNumber {
    const ONE: Self = RationalNumber(BigRational::ONE);
}

impl One for RationalNumber {
    fn one() -> Self {
        RationalNumber(BigRational::ONE)
    }
}

impl ConstZero for RationalNumber {
    const ZERO: Self = RationalNumber(BigRational::ZERO);
}

impl Zero for RationalNumber {
    fn zero() -> Self {
        RationalNumber(BigRational::ZERO)
    }

    fn is_zero(&self) -> bool {
        self.0.is_zero()
    }
}
