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

    fn layout_sequence<'a>(
        sequence: SequenceRef<'a>,
        cursor: Option<&Cursor>,
    ) -> MeasurementResult<'a, Self>;
    fn layout_container<'a>(
        container: ContainerRef<'a>,
        cursor: Option<&Cursor>,
    ) -> MeasurementResult<'a, Self>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HighlightRange {
    None,
    All,
    Range { min: usize, max: usize },
}

/// A reference to a specific kind of node for rendering purposes
pub enum NodeKindRef<'a, L: LayoutEngine> {
    Text {
        text: &'a str,
        highlight_range: HighlightRange,
    },
    Sequence {
        sequence: Vec<PositionedNodeRef<'a, L>>,
        highlighted: bool,
    },
    Operator {
        ch: char,
        highlighted: bool,
    },
    SingleSequence {
        child_sequence: Box<PositionedNodeRef<'a, L>>,
        highlighted: bool,
    },
    Fraction {
        numerator: Box<PositionedNodeRef<'a, L>>,
        denominator: Box<PositionedNodeRef<'a, L>>,
        highlighted: bool,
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

pub struct MeasurementResult<'a, L: LayoutEngine> {
    pub kind: NodeKindRef<'a, L>,

    /// The cursor position (if any). Is stored as (x, y, height).
    /// Is a difference from the current measurement's rect's upper left
    pub cursor_pos: Option<(L::Unit, L::Unit, L::Unit)>,
    pub measurement: Measurement<L::Unit>,
}

#[derive(PartialEq, Eq)]
pub struct PositionedNodeRef<'a, L: LayoutEngine> {
    /// x difference from the parent's x, not global
    pub x: L::Unit,
    /// y difference from the parent's y, not global
    pub y: L::Unit,

    pub kind: NodeKindRef<'a, L>,
    pub measurement: Measurement<L::Unit>,
}

impl<L: LayoutEngine> PositionedNodeRef<'_, L> {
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

        impl<L: LayoutEngine> Clone for PositionedNodeRef<'_, L>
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

        impl<L: LayoutEngine> Clone for NodeKindRef<'_, L>
        where
            L::Unit: Clone,
        {
            fn clone(&self) -> Self {
                match self {
                    Self::Text {
                        text,
                        highlight_range,
                    } => Self::Text {
                        text: text,
                        highlight_range: highlight_range.clone(),
                    },
                    Self::Sequence {
                        sequence,
                        highlighted,
                    } => Self::Sequence {
                        sequence: sequence.clone(),
                        highlighted: highlighted.clone(),
                    },
                    Self::Operator { ch, highlighted } => Self::Operator {
                        ch: ch.clone(),
                        highlighted: highlighted.clone(),
                    },
                    Self::SingleSequence {
                        child_sequence,
                        highlighted,
                    } => Self::SingleSequence {
                        child_sequence: child_sequence.clone(),
                        highlighted: highlighted.clone(),
                    },
                    Self::Fraction {
                        numerator,
                        denominator,
                        highlighted,
                    } => Self::Fraction {
                        numerator: numerator.clone(),
                        denominator: denominator.clone(),
                        highlighted: highlighted.clone(),
                    },
                }
            }
        }
    }

    mod eq {
        use super::*;

        impl<L: LayoutEngine> Eq for NodeKindRef<'_, L>
        where
            L::Unit: Eq,
            Self: PartialEq,
        {
        }
        impl<L: LayoutEngine> PartialEq for NodeKindRef<'_, L>
        where
            L::Unit: PartialEq,
            L: PartialEq,
        {
            fn eq(&self, other: &Self) -> bool {
                match (self, other) {
                    (
                        Self::Text {
                            text: l_text,
                            highlight_range: l_highlight_range,
                        },
                        Self::Text {
                            text: r_text,
                            highlight_range: r_highlight_range,
                        },
                    ) => l_text == r_text && l_highlight_range == r_highlight_range,
                    (
                        Self::Sequence {
                            sequence: l_sequence,
                            highlighted: l_highlighted,
                        },
                        Self::Sequence {
                            sequence: r_sequence,
                            highlighted: r_highlighted,
                        },
                    ) => l_sequence == r_sequence && l_highlighted == r_highlighted,
                    (
                        Self::Operator {
                            ch: l_ch,
                            highlighted: l_highlighted,
                        },
                        Self::Operator {
                            ch: r_ch,
                            highlighted: r_highlighted,
                        },
                    ) => l_ch == r_ch && l_highlighted == r_highlighted,
                    (
                        Self::SingleSequence {
                            child_sequence: l_child_sequence,
                            highlighted: l_highlighted,
                        },
                        Self::SingleSequence {
                            child_sequence: r_child_sequence,
                            highlighted: r_highlighted,
                        },
                    ) => l_child_sequence == r_child_sequence && l_highlighted == r_highlighted,
                    (
                        Self::Fraction {
                            numerator: l_numerator,
                            denominator: l_denominator,
                            highlighted: l_highlighted,
                        },
                        Self::Fraction {
                            numerator: r_numerator,
                            denominator: r_denominator,
                            highlighted: r_highlighted,
                        },
                    ) => {
                        l_numerator == r_numerator
                            && l_denominator == r_denominator
                            && l_highlighted == r_highlighted
                    }
                    _ => false,
                }
            }
        }
    }

    mod debug {
        use super::*;
        use std::fmt::Debug;

        impl<L: LayoutEngine> Debug for MeasurementResult<'_, L>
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

        impl<L: LayoutEngine> Debug for PositionedNodeRef<'_, L>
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

        impl<L: LayoutEngine> Debug for NodeKindRef<'_, L>
        where
            L::Unit: Debug,
        {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                match self {
                    Self::Text {
                        text,
                        highlight_range,
                    } => f
                        .debug_struct("Text")
                        .field("text", text)
                        .field("highlight_range", highlight_range)
                        .finish(),
                    Self::Sequence {
                        sequence,
                        highlighted,
                    } => f
                        .debug_struct("Sequence")
                        .field("sequence", sequence)
                        .field("highlighted", highlighted)
                        .finish(),
                    Self::Operator { ch, highlighted } => f
                        .debug_struct("Operator")
                        .field("ch", ch)
                        .field("highlighted", highlighted)
                        .finish(),
                    Self::SingleSequence {
                        child_sequence,
                        highlighted,
                    } => f
                        .debug_struct("SingleSequence")
                        .field("child_sequence", child_sequence)
                        .field("highlighted", highlighted)
                        .finish(),
                    Self::Fraction {
                        numerator,
                        denominator,
                        highlighted,
                    } => f
                        .debug_struct("Fraction")
                        .field("numerator", numerator)
                        .field("denominator", denominator)
                        .field("highlighted", highlighted)
                        .finish(),
                }
            }
        }
    }
}
