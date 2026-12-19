use super::*;

mod event_handling;
mod mutable;
mod reference;

macro_rules! container_kind {
    ($($(#[doc = $doc:literal])?$func_name:ident([$count:literal]) -> $variant_name:ident {$($sequence_var_name:ident,)* };)*) => {
        #[derive(Clone, Debug, PartialEq, Eq, Hash)]
        #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
        pub enum ContainerKind {
            $(
                $variant_name {
                    $(
                        $sequence_var_name: SequenceId,
                    )*
                },
            )*
        }

        #[derive(Clone, Debug, PartialEq, Eq, Hash)]
        #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
        pub enum OwnedContainerKind {
            $(
                $(#[doc = $doc])?
                $variant_name {
                    $(
                        $sequence_var_name: OwnedSequence,
                    )*
                },
            )*
        }


        impl ContainerKind {
            $(
                pub fn $func_name(seq_ids: [SequenceId; $count]) -> Self {
                    let mut ids = seq_ids.into_iter();

                    Self::$variant_name {
                        $(
                            $sequence_var_name: ids.next()
                                .expect(
                                    stringify!(Supplied count should match number of variables in macro for $func_name)
                                ),
                        )*
                    }
                }
            )*
        }
    };
}

container_kind!(
    fraction([2]) -> Fraction {
        numerator, denominator,
    };

    // Scripts
    sub_script([1]) -> SubScript {
        sequence,
    };
    super_script([1]) -> SuperScript {
        sequence,
    };

    // Big operators
    sum([3]) -> Sum {
        upper_bound, variable_definition, expression,
    };
    product([3]) -> Product {
        upper_bound, variable_definition, expression,
    };

    /*
     * # Coming soon...
     *
     * // Brackets
     * #[doc = "A set of brackets with only the starting bracket defined"]
     * partial_brackets_start([1]) -> PartialBracketsStart {
     *     expression,
     * };
     * #[doc = "A set of brackets with only the ending bracket defined"]
     * partial_brackets_end([1]) -> PartialBracketsEnd {
     *     expression,
     * };
     * brackets([1]) -> Brackets {
     *     expression,
     * };
     *
     * And...
     *  - Set notation
     *  - Piecewise brackets
     *  - Vectors and coordinates
     *  - Matrices
     *  - Grid align
     */
);

#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Container {
    pub(super) kind: ContainerKind,

    pub(super) parent_id: SequenceId,
}

impl Container {
    pub fn kind(&self) -> &ContainerKind {
        &self.kind
    }

    pub fn parent_id(&self) -> SequenceId {
        self.parent_id
    }

    pub(super) fn new_unchecked(parent_id: SequenceId, kind: ContainerKind) -> Self {
        Self { parent_id, kind }
    }
}

#[derive(Debug, Copy)]
pub struct ContainerRef<'a> {
    id: ContainerId,
    tree: &'a Tree,
    container: &'a Container,
}

pub struct ContainerMut<'a> {
    /// On construction this is guaranteed to exist
    pub(super) id: ContainerId,

    /// Mutating tree must not allow `Self::id` to become invalid
    pub(super) tree: &'a mut Tree,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct OwnedContainer(pub OwnedContainerKind);
