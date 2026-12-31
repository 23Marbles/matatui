use num_traits::Num;

use crate::{
    editor::cursor::Cursor,
    tree::{ContainerRef, OperatorKind, SequenceRef},
};

mod position;
pub use position::Position;

/// A trait used by `LayoutEngine` implementors in order to measure the dimensions of a character.
/// The measurement measures from the baseline of the text.
pub trait FontLayout<U: Num> {
    /// Measure the size of an `char`.
    fn measure_char(&self, ch: char) -> Measurement<U>;
}

/// A trait that recursively lays out the elements of a tree as `Measurement`s
pub trait LayoutEngine {
    /// The type which all measurements are taken in. E.g. u16 in terminals,
    /// f64 for guis etc.
    type Unit: Num;

    /// The algorithm which will be used in order to measure the text.
    type FontLayout: FontLayout<Self::Unit>;

    fn layout_sequence(
        sequence: SequenceRef,
        highlighted: bool,
        cursor: Option<&Cursor>,
    ) -> MeasurementResult<Self>;
    fn layout_container(
        container: ContainerRef,
        highlighted: bool,
        cursor: Option<&Cursor>,
    ) -> MeasurementResult<Self>;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Delimiter {
    Assumed(DelimiterKind),
    Known(DelimiterKind),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum DelimiterKind {
    // ()
    OpeningBracket,
    ClosingBracket,
    // []
    OpeningSquareBracket,
    ClosingSquareBracket,
    // {}
    OpeningCurlyBracket,
    ClosingCurlyBracket,
    // ||
    VerticalLine,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum BigOperatorKind {
    Product,
    Sum,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(
    feature = "serde",
    serde(bound(
        serialize = "L::Unit: serde::Serialize, L: serde::Serialize",
        deserialize = "L::Unit: serde::Deserialize<'de>, L: serde::Deserialize<'de>"
    ))
)]
/// A reference to a specific kind of node for rendering purposes
pub enum NodeKindRef<L: LayoutEngine + ?Sized> {
    Char {
        ch: char,
    },
    Operator {
        kind: OperatorKind,
    },
    Sequence {
        sequence: Vec<PositionedNodeRef<L>>,
    },
    SingleSequence {
        child_sequence: Box<PositionedNodeRef<L>>,
    },
    Fraction {
        numerator: Box<PositionedNodeRef<L>>,
        /// The size of the middle bar
        middle_separator: (Position<L::Unit>, Measurement<L::Unit>),
        denominator: Box<PositionedNodeRef<L>>,
    },
    BigOperator {
        kind: BigOperatorKind,
        big_operator_pos: (Position<L::Unit>, Measurement<L::Unit>),
        upper_bound: Box<PositionedNodeRef<L>>,
        variable_definition: Box<PositionedNodeRef<L>>,
    },
    Delimited {
        opening_delimiter: (Delimiter, Position<L::Unit>, Measurement<L::Unit>),
        closing_delimiter: (Delimiter, Position<L::Unit>, Measurement<L::Unit>),
        contained_sequence: Box<PositionedNodeRef<L>>,
    },
}

/// A non-positioned measurement with an ascent and descent
#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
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

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(
    feature = "serde",
    serde(bound(
        serialize = "L::Unit: serde::Serialize, L: serde::Serialize",
        deserialize = "L::Unit: serde::Deserialize<'de>, L: serde::Deserialize<'de>"
    ))
)]
pub struct MeasurementResult<L: LayoutEngine + ?Sized> {
    pub kind: NodeKindRef<L>,

    /// The cursor position (if any). Is stored as (x, y, height).
    /// Is a difference from the current measurement's rect's upper left
    pub cursor_pos: Option<(Position<L::Unit>, L::Unit)>,
    pub measurement: Measurement<L::Unit>,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(
    feature = "serde",
    serde(bound(
        serialize = "L::Unit: serde::Serialize, L: serde::Serialize",
        deserialize = "L::Unit: serde::Deserialize<'de>, L: serde::Deserialize<'de>"
    ))
)]
pub struct PositionedNodeRef<L: LayoutEngine + ?Sized> {
    pub position: Position<L::Unit>,
    pub highlighted: bool,

    pub kind: NodeKindRef<L>,
    pub measurement: Measurement<L::Unit>,
}

impl<L: LayoutEngine> PositionedNodeRef<L> {
    #[inline(always)]
    pub fn right(&self) -> L::Unit
    where
        L::Unit: Clone,
    {
        self.position.x.clone() + self.measurement.width.clone()
    }

    #[inline(always)]
    pub fn bottom(&self) -> L::Unit
    where
        L::Unit: Clone,
    {
        self.position.y.clone() - self.measurement.height()
    }
}
