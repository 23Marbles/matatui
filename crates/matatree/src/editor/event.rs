use bitflags::bitflags;

use crate::tree::OperatorKind;

bitflags! {
    #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
    pub struct CharInsertOptions: u8 {
        /// Allows implicit transformation of `char` to [`OperatorKind`]
        const IMPLICIT_OPERATORS = 1;
        /// Allows implicit transformation of `char` to `ContainerKind`s
        const IMPLICIT_CONTAINERS = 1;
    }
}

bitflags! {
    #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
    pub struct CursorModifiers: u8 {
        const SELECT = 1;
        const JUMP = 2;
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Event {
    MoveCursorLogical {
        direction: CursorDirection,
        modifiers: CursorModifiers,
    },
    Backspace,
    Delete,
    Insert(InsertItem),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum InsertItem {
    Fraction,
    SuperScript,
    SubScript,
    Operator(OperatorKind),
    Char(char),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CursorDirection {
    Left,

    Right,
}
