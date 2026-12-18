use num_traits::Num;

use crate::{
    editor::cursor::Cursor,
    tree::{ContainerRef, SequenceRef},
};

/// A trait used by `LayoutEngine` implementors in order to measure the dimensions of a peice of text.
/// The measurement measures from the baseline of the text.
pub trait FontLayout<U: Num> {
    /// Measure the size of an &str. This comes with a width, ascent and descent
    /// for accurate positioning around a baseline.
    fn measure_str(&self, s: &str) -> Measurement<U>;
}

/// A trait that recursively lays out the elements of a tree as `Measurement`s
pub trait LayoutEngine: Sized {
    /// The type which all measurements are taken in. E.g. u16 in terminals,
    /// f64 for guis etc.
    type Unit: Num;

    /// The algorithm which will be used in order to measure the text.
    type FontLayout: FontLayout<Self::Unit>;

    fn layout_sequence(sequence: SequenceRef, cursor: Option<&Cursor>) -> MeasurementResult<Self>;
    fn layout_container(
        container: ContainerRef,
        cursor: Option<&Cursor>,
    ) -> MeasurementResult<Self>;
}

/// A reference to a specific kind of node for rendering purposes
pub enum NodeKindRef<L: LayoutEngine> {
    Char {
        ch: char,
    },
    Sequence {
        sequence: Vec<PositionedNodeRef<L>>,
    },
    SingleSequence {
        child_sequence: Box<PositionedNodeRef<L>>,
    },
    Fraction {
        numerator: Box<PositionedNodeRef<L>>,
        denominator: Box<PositionedNodeRef<L>>,
    },
}

/// A non-positioned measurement with an ascent and descent
#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq)]
pub struct Measurement<U: Num> {
    /// The width of the measurement
    pub width: U,

    /// The height above the baseline
    pub ascent: U,
    /// The height below the baseline
    pub descent: U,
}

impl<U: Num + Clone> Measurement<U> {
    /// The height of the measurement.
    #[inline(always)]
    pub fn height(&self) -> U {
        self.ascent.clone() + self.descent.clone()
    }
}

pub struct MeasurementResult<L: LayoutEngine> {
    pub kind: NodeKindRef<L>,
    pub highlighted: bool,

    /// The cursor position (if any). Is stored as (x, y, height).
    /// Is a difference from the current measurement's rect's upper left
    pub cursor_pos: Option<(L::Unit, L::Unit, L::Unit)>,
    pub measurement: Measurement<L::Unit>,
}

#[derive(PartialEq, Eq)]
pub struct PositionedNodeRef<L: LayoutEngine> {
    /// x difference from the parent's x, not global
    pub x: L::Unit,
    /// y difference from the parent's y, not global
    pub y: L::Unit,

    pub kind: NodeKindRef<L>,
    pub measurement: Measurement<L::Unit>,
}

impl<L: LayoutEngine> PositionedNodeRef<L> {
    #[inline(always)]
    pub fn right(&self) -> L::Unit
    where
        L::Unit: Clone,
    {
        self.x.clone() + self.measurement.width.clone()
    }

    #[inline(always)]
    pub fn bottom(&self) -> L::Unit
    where
        L::Unit: Clone,
    {
        self.y.clone() - self.measurement.height()
    }
}

mod impls {
    use super::*;

    mod clone {
        use crate::layout::{LayoutEngine, NodeKindRef, PositionedNodeRef};

        impl<L: LayoutEngine> Clone for PositionedNodeRef<L>
        where
            L::Unit: Clone,
        {
            fn clone(&self) -> Self {
                Self {
                    x: self.x.clone(),
                    y: self.y.clone(),
                    kind: self.kind.clone(),
                    measurement: self.measurement.clone(),
                }
            }
        }

        impl<L: LayoutEngine> Clone for NodeKindRef<L>
        where
            L::Unit: Clone,
        {
            fn clone(&self) -> Self {
                match self {
                    Self::Char { ch } => Self::Char { ch: ch.clone() },
                    Self::Sequence { sequence } => Self::Sequence {
                        sequence: sequence.clone(),
                    },
                    Self::SingleSequence { child_sequence } => Self::SingleSequence {
                        child_sequence: child_sequence.clone(),
                    },
                    Self::Fraction {
                        numerator,
                        denominator,
                    } => Self::Fraction {
                        numerator: numerator.clone(),
                        denominator: denominator.clone(),
                    },
                }
            }
        }
    }

    mod eq {
        use super::*;

        impl<L: LayoutEngine> Eq for NodeKindRef<L>
        where
            L::Unit: Eq,
            Self: PartialEq,
        {
        }
        impl<L: LayoutEngine> PartialEq for NodeKindRef<L>
        where
            L::Unit: PartialEq,
            L: PartialEq,
        {
            fn eq(&self, other: &Self) -> bool {
                match (self, other) {
                    (Self::Char { ch: l_ch }, Self::Char { ch: r_ch }) => l_ch == r_ch,
                    (
                        Self::Sequence {
                            sequence: l_sequence,
                        },
                        Self::Sequence {
                            sequence: r_sequence,
                        },
                    ) => l_sequence == r_sequence,
                    (
                        Self::SingleSequence {
                            child_sequence: l_child_sequence,
                        },
                        Self::SingleSequence {
                            child_sequence: r_child_sequence,
                        },
                    ) => l_child_sequence == r_child_sequence,
                    (
                        Self::Fraction {
                            numerator: l_numerator,
                            denominator: l_denominator,
                        },
                        Self::Fraction {
                            numerator: r_numerator,
                            denominator: r_denominator,
                        },
                    ) => l_numerator == r_numerator && l_denominator == r_denominator,
                    _ => false,
                }
            }
        }
    }

    mod debug {
        use super::*;
        use std::fmt::Debug;

        impl<L: LayoutEngine> Debug for MeasurementResult<L>
        where
            L::Unit: Debug,
        {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.debug_struct("MeasurementResult")
                    .field("kind", &self.kind)
                    .field("cursor_pos", &self.cursor_pos)
                    .field("measurement", &self.measurement)
                    .finish()
            }
        }

        impl<L: LayoutEngine> Debug for PositionedNodeRef<L>
        where
            L::Unit: Debug,
        {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.debug_struct("PositionedNodeRef")
                    .field("x", &self.x)
                    .field("y", &self.y)
                    .field("kind", &self.kind)
                    .field("measurement", &self.measurement)
                    .finish()
            }
        }

        impl<L: LayoutEngine> Debug for NodeKindRef<L>
        where
            L::Unit: Debug,
        {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                match self {
                    Self::Char { ch } => f.debug_struct("Char").field("ch", ch).finish(),
                    Self::Sequence { sequence } => f
                        .debug_struct("Sequence")
                        .field("sequence", sequence)
                        .finish(),
                    Self::SingleSequence { child_sequence } => f
                        .debug_struct("SingleSequence")
                        .field("child_sequence", child_sequence)
                        .finish(),
                    Self::Fraction {
                        numerator,
                        denominator,
                    } => f
                        .debug_struct("Fraction")
                        .field("numerator", numerator)
                        .field("denominator", denominator)
                        .finish(),
                }
            }
        }
    }
}
