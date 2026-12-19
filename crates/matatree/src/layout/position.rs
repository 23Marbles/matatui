use num_traits::{ConstZero, Num};

/// A position, this is measured from the parent's top left corner
#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq)]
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

bin_op_position!(add);
bin_op_position!(sub);
bin_op_position!(mul);
bin_op_position!(div);
bin_op_position!(rem);
