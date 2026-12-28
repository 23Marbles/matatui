use super::*;

macro_rules! impl_binary_ops {
    (
        $lhs:ty,
        $rhs:ty => $output:ty {
            $(
                $trait:ident::$method:ident => |$a_var:ident, $b_var:ident| $body:expr
            ),* $(,)?
        }
    ) => {
        $(
            impl std::ops::$trait<$rhs> for $lhs {
                type Output = $output;

                fn $method($a_var, $b_var: $rhs) -> Self::Output {
                    $body
                }
            }
        )*
    };
}

impl_binary_ops!(
    RationalNumber,
    RationalNumber => RationalNumber {
        Add::add => |self, b| Self(self.0.add(b.0)),
        Sub::sub => |self, b| Self(self.0.sub(b.0)),
        Mul::mul => |self, b| Self(self.0.mul(b.0)),
        Div::div => |self, b| Self(self.0.div(b.0)),
        Rem::rem => |self, b| Self(self.0.rem(b.0)),
    }
);
impl_binary_ops!(
    Interval,
    Interval => ApproxNumber {}
);
impl_binary_ops!(
    ApproxNumber,
    ApproxNumber => ApproxNumber {}
);
impl_binary_ops!(
    ComplexNumber,
    ComplexNumber => ComplexNumber {}
);
impl_binary_ops!(
    Interval,
    RationalNumber => ApproxNumber {}
);
impl_binary_ops!(
    ApproxNumber,
    RationalNumber => ApproxNumber {}
);
impl_binary_ops!(
    ComplexNumber,
    RationalNumber => ComplexNumber {}
);

mod _z_old {
    macro_rules! __value_binop_with_type {
        (
            $trait_name:ident<$variant:ident($type_name:path)>::$trait_fn:ident();
            $trait_assign:ident::$assign_fn:ident()$(;)?
        ) => {
            impl $trait_name<$type_name> for crate::value::Value {
                type Output = Self;

                fn $trait_fn(self, rhs: $type_name) -> Self::Output {
                    self.$trait_fn(crate::value::Value::$variant(rhs))
                }
            }

            impl $trait_name<crate::value::Value> for $type_name {
                type Output = crate::value::Value;

                fn $trait_fn(self, rhs: crate::value::Value) -> Self::Output {
                    crate::value::Value::$variant(self).$trait_fn(rhs)
                }
            }

            impl $trait_assign<$type_name> for crate::value::Value {
                fn $assign_fn(&mut self, rhs: $type_name) {
                    self.$assign_fn(crate::value::Value::$variant(rhs))
                }
            }
        };
    }

    macro_rules! __value_binop {(
        $trait_name:ident::$trait_fn:ident();
        $trait_assign:ident::$assign_fn:ident()$(;)?
    ) => {
        impl $trait_name for crate::value::Value {
            type Output = Self;

            fn $trait_fn(self, rhs: Self) -> Self::Output {
                match (self, rhs) {
                    (crate::value::Value::Rational(a), crate::value::Value::Rational(b)) => Self::Rational(a.$trait_fn(b)),
                    (crate::value::Value::Rational(a), crate::value::Value::ApproximateNumber(b)) => {
                        Self::ApproximateNumber(a.$trait_fn(b))
                    }
                    (crate::value::Value::ApproximateNumber(a), crate::value::Value::Rational(b)) => {
                        Self::ApproximateNumber(a.$trait_fn(b))
                    }
                    (crate::value::Value::ApproximateNumber(a), crate::value::Value::ApproximateNumber(b)) => {
                        Self::ApproximateNumber(a.$trait_fn(b))
                    }
                }
            }
        }

        impl $trait_assign for crate::value::Value {
            fn $assign_fn(&mut self, rhs: Self) {
                *self = self.clone().$trait_fn(rhs)
            }
        }

        value_binop_with_type!($trait_name<Rational(crate::value::RationalNumber)>::$trait_fn(); $trait_assign::$assign_fn());
        value_binop_with_type!($trait_name<ApproximateNumber(crate::value::ApproxNumber)>::$trait_fn(); $trait_assign::$assign_fn());
        };
    }

    macro_rules! __binop_rational {
        (
            $trait_name:ident::$trait_fn:ident();
            $trait_assign:ident::$trait_assign_fn:ident()$(;)?
        ) => {
            impl $trait_name for crate::value::RationalNumber {
                type Output = Self;

                fn $trait_fn(self, rhs: Self) -> Self::Output {
                    Self(self.0.$trait_fn(rhs.0))
                }
            }
        };
    }

    macro_rules! __binop_approx {
        (
            $trait_name:ident::$trait_fn:ident() {
                $ident_1:ident $op_1:tt $ident_2:ident;
                $ident_3:ident $op_2:tt $ident_4:ident;
            }
        ) => {
            impl $trait_name for crate::value::ApproxNumber {
                type Output = Self;

                fn $trait_fn(self, rhs: Self) -> Self::Output {
                    Self {
                        lower_bound: self.$ident_1 $op_1 rhs.$ident_2,
                        upper_bound: self.$ident_3 $op_2 rhs.$ident_4,
                        ..self
                    }
                }
            }
        };
    }

    macro_rules! __binop_approx_rational {
        (
            $trait_name:ident::$trait_fn:ident();
            $trait_assign:ident::$trait_assign_fn:ident()$(;)?
        ) => {
            binop_rational!(
                $trait_name::$trait_fn();
                $trait_assign::$trait_assign_fn();
            );

            impl $trait_name<crate::value::RationalNumber> for crate::value::ApproxNumber {
                type Output = Self;

                fn $trait_fn(self, rhs: crate::value::RationalNumber) -> Self::Output {
                    Self {
                        lower_bound: self.lower_bound.$trait_fn(rhs.0.clone()),
                        upper_bound: self.upper_bound.$trait_fn(rhs.0),
                        ..self
                    }
                }
            }

            impl $trait_name<crate::value::ApproxNumber> for crate::value::RationalNumber {
                type Output =
                <crate::value::ApproxNumber as $trait_name<crate::value::RationalNumber>>::Output;

                fn $trait_fn(self, rhs: crate::value::ApproxNumber) -> Self::Output {
                    rhs.$trait_fn(self)
                }
            }

            impl $trait_assign for crate::value::RationalNumber {
                fn $trait_assign_fn(&mut self, rhs: Self) {
                    self.0.$trait_assign_fn(rhs.0)
                }
            }

            impl $trait_assign<crate::value::RationalNumber> for crate::value::ApproxNumber {
                fn $trait_assign_fn(&mut self, rhs: crate::value::RationalNumber) {
                    self.lower_bound.$trait_assign_fn(rhs.0.clone());
                    self.upper_bound.$trait_assign_fn(rhs.0);
                }
            }
        };
    }
}
