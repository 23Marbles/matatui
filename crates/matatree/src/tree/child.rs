use std::fmt::{Display, Write};

use super::*;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Atom {
    Char(char),

    Operator(OperatorKind),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum OperatorKind {
    Mul,
    Add,
    Sub,
    GreaterThan,
    LessThan,
    GreaterThanOrEqual,
    LessThanOrEqual,
    Equal,
}

impl OperatorKind {
    pub fn to_char(&self) -> char {
        match self {
            Self::Mul => '×',
            Self::Add => '+',
            Self::Sub => '-',
            Self::GreaterThan => '>',
            Self::LessThan => '<',
            Self::Equal => '=',
            Self::GreaterThanOrEqual => '≥',
            Self::LessThanOrEqual => '≤',
        }
    }
}

impl Display for OperatorKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_char(self.to_char())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Child {
    Atom(Atom),

    Container(ContainerId),
}

#[derive(Debug, Clone, PartialEq)]
pub enum ChildRef<'a> {
    Atom(&'a Atom),

    Container(ContainerRef<'a>),
}

pub enum ChildMut<'a> {
    Atom(&'a mut Atom),

    Container(&'a mut Container),
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum OwnedChild {
    Atom(Atom),

    Container(OwnedContainer),
}

pub struct Children<'a> {
    parent: SequenceRef<'a>,
}

impl<'a> Children<'a> {
    pub fn new(parent: SequenceRef<'a>) -> Self {
        Self { parent }
    }
}

impl<'a> IntoIterator for Children<'a> {
    type Item = ChildRef<'a>;

    type IntoIter = ChildIter<'a>;

    fn into_iter(self) -> Self::IntoIter {
        ChildIter::new(self.parent)
    }
}

pub struct ChildIter<'a> {
    parent: SequenceRef<'a>,

    /// Is the index about to be taken by the iterator
    next_index: usize,
    /// Is the index that has just been taken by the iterator
    next_back_index: usize,
}

impl<'a> ChildIter<'a> {
    pub fn new(parent: SequenceRef<'a>) -> Self {
        Self {
            parent,
            next_index: 0,
            next_back_index: parent.child_count(),
        }
    }
}

impl<'a> Iterator for ChildIter<'a> {
    type Item = ChildRef<'a>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.next_index >= self.next_back_index {
            return None;
        }

        let child = self.parent.get_child(self.next_index)?;
        self.next_index += 1;
        Some(child)
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let len = self.next_back_index.saturating_sub(self.next_index);

        (len, Some(len))
    }
}

impl ExactSizeIterator for ChildIter<'_> {}

impl DoubleEndedIterator for ChildIter<'_> {
    fn next_back(&mut self) -> Option<Self::Item> {
        self.next_back_index = self.next_back_index.checked_sub(1)?;

        if self.next_index > self.next_back_index {
            return None;
        }

        Some(
            self.parent.get_child(self.next_back_index).expect(
                "index should be less than `len()` due to subtracting before finding child",
            ),
        )
    }
}
