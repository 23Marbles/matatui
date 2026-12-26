use num_traits::{ConstZero, Num};

/// A position, this is measured from the parent's top left corner
#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Position<U: Num> {
    /// x difference from the parent's x, not global
    pub x: U,
    /// y difference from the parent's y, not global
    pub y: U,
}

impl<U: Num + ConstZero> Position<U> {
    pub const ZERO: Self = Self {
        x: U::ZERO,
        y: U::ZERO,
    };

    pub const fn new(x: U, y: U) -> Self {
        Self { x, y }
    }
}

macro_rules! bin_op_position {
    ($op_name:ident, $coord:ident) => {
        paste::paste! {
            impl<U: Num> Position<U> {
                pub fn [<$op_name _ $coord>](self, [<$coord _rhs>]: U) -> Self {
                    Self {
                        $coord: self.$coord.$op_name([<$coord _rhs>]),
                        ..self
                    }
                }
            }
        }
    };
    ($op_name:ident) => {
        bin_op_position!($op_name, x);
        bin_op_position!($op_name, y);
    };
}

macro_rules! bin_op_assign_position {
    ($op_trait:ident, $op_name:ident, $coord:ident) => {
        paste::paste! {
            impl<U: Num + $op_trait> Position<U> {
                pub fn [<$op_name _ $coord>](&mut self, [<$coord _rhs>]: U) {
                    self.$coord.$op_name([<$coord _rhs>])
                }
            }
        }
    };
    ($op_trait:ident::$op_name:ident) => {
        bin_op_assign_position!($op_trait, $op_name, x);
        bin_op_assign_position!($op_trait, $op_name, y);
    };
}

macro_rules! saturating_bin_op_position {
    ($op_trait:ident, $op_name:ident, $coord:ident) => {
        paste::paste! {
            impl<U: Num + $op_trait> Position<U> {
                pub fn [<$op_name _ $coord>](self, [<$coord _rhs>]: &U) -> Self {
                    Self {
                        $coord: self.$coord.$op_name([<$coord _rhs>]),
                        ..self
                    }
                }
            }
        }
    };
    ($op_trait:ident::$op_name:ident) => {
        saturating_bin_op_position!($op_trait, $op_name, x);
        saturating_bin_op_position!($op_trait, $op_name, y);
    };
}

macro_rules! checked_bin_op_position {
    ($op_trait:ident, $op_name:ident, $coord:ident) => {
        paste::paste! {
            impl<U: Num + $op_trait> Position<U> {
                pub fn [<$op_name _ $coord>](self, [<$coord _rhs>]: &U) -> Option<Self> {
                    Some(Self {
                        $coord: self.$coord.$op_name([<$coord _rhs>])?,
                        ..self
                    })
                }
            }
        }
    };
    ($op_trait:ident::$op_name:ident) => {
        checked_bin_op_position!($op_trait, $op_name, x);
        checked_bin_op_position!($op_trait, $op_name, y);
    };
}

bin_op_position!(add);
bin_op_position!(sub);
bin_op_position!(mul);
bin_op_position!(div);
bin_op_position!(rem);

use std::ops::{AddAssign, DivAssign, MulAssign, RemAssign, SubAssign};

bin_op_assign_position!(AddAssign::add_assign);
bin_op_assign_position!(SubAssign::sub_assign);
bin_op_assign_position!(MulAssign::mul_assign);
bin_op_assign_position!(DivAssign::div_assign);
bin_op_assign_position!(RemAssign::rem_assign);

use num_traits::{CheckedAdd, CheckedDiv, CheckedMul, CheckedRem, CheckedSub};

checked_bin_op_position!(CheckedAdd::checked_add);
checked_bin_op_position!(CheckedSub::checked_sub);
checked_bin_op_position!(CheckedMul::checked_mul);
checked_bin_op_position!(CheckedDiv::checked_div);
checked_bin_op_position!(CheckedRem::checked_rem);

use num_traits::{SaturatingAdd, SaturatingMul, SaturatingSub};

saturating_bin_op_position!(SaturatingAdd::saturating_add);
saturating_bin_op_position!(SaturatingSub::saturating_sub);
saturating_bin_op_position!(SaturatingMul::saturating_mul);
