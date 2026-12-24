use super::*;

pub(crate) mod event_handling;
mod mutable;
mod reference;

macro_rules! container_kind {
    (
        $(
            $(#[doc = $doc:literal])?
            ::$func_name:ident([$count:literal]) -> $variant_name:ident {
                $(
                    $sequence_var_name:ident,
                )*
            };
        )*
        $(
            $(#[doc = $enum_doc:literal])?
            enum $enum_func_name:ident([$enum_count:literal]) -> $enum_variant_name:ident {
                $enum_var_name:ident: $enum_name:ident,
                $(
                    $sub_sequence_var:ident: SequenceId,
                )*

                $(
                    ::$sub_func_name:ident() -> $sub_variant:ident;
                )*
            };
        )*
    ) => {
        #[derive(Clone, Debug, PartialEq, Eq, Hash)]
        #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
        pub enum ContainerKind {
            $(
                $(#[doc = $doc])?
                $variant_name {
                    $(
                        $sequence_var_name: SequenceId,
                    )*
                },
            )*

            $(
                $(#[doc = $enum_doc])?
                $enum_variant_name {
                    $enum_var_name: $enum_name,
                    $(
                        $sub_sequence_var: SequenceId,
                    )*
                },
            )*
        }

        paste::paste!(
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

                $(
                    $(#[doc = $enum_doc])?
                    $enum_variant_name {
                        $enum_var_name: $enum_name,
                        $(
                            $sub_sequence_var: OwnedSequence,
                        )*
                    },
                )*
            }
        );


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

                paste::paste!(
                    pub fn [<$func_name _from_iter>](mut seq_ids: impl std::iter::Iterator<Item = SequenceId>) -> Self {
                        let ids = std::array::from_fn(|_|
                            seq_ids.next()
                            .expect(stringify!(Iterator len should match number of variables in $variant_name))
                        );

                        assert_eq!(seq_ids.next(), None);

                        Self::$func_name(ids)
                    }
                );
            )*

            $(
                $(
                    #[inline(always)]
                    pub fn $sub_func_name(seq_ids: [SequenceId; $enum_count]) -> Self {
                        Self::$enum_func_name(seq_ids, $enum_name::$sub_variant)
                    }

                    paste::paste!(
                        #[inline(always)]
                        pub fn [<$sub_func_name _from_iter>](seq_ids: impl std::iter::Iterator<Item = SequenceId>) -> Self {
                            Self::[<$enum_func_name _from_iter>](seq_ids, $enum_name::$sub_variant)
                        }
                    );
                )*

                pub fn $enum_func_name(seq_ids: [SequenceId; $enum_count], $enum_var_name: $enum_name) -> Self {
                    let mut ids = seq_ids.into_iter();

                    Self::$enum_variant_name {
                        $enum_var_name,
                        $(
                            $sub_sequence_var: ids.next()
                                .expect(
                                    stringify!(Supplied count should match number of variables in macro for $enum_func_name)
                                ),
                        )*
                    }
                }

                paste::paste!(
                    pub fn [<$enum_func_name _from_iter>](
                        mut seq_ids: impl std::iter::Iterator<Item = SequenceId>,
                        $enum_var_name: $enum_name
                    ) -> Self {
                        let ids = std::array::from_fn(|_|
                            seq_ids.next()
                            .expect(stringify!(Iterator len should match number of variables in $enum_name))
                        );

                        assert_eq!(seq_ids.next(), None);

                        Self::$enum_func_name(ids, $enum_var_name)
                    }
                );
            )*

            pub fn seq_ids(&self) -> Vec<SequenceId> {
                match self {
                    $(ContainerKind::$variant_name {$(
                        $sequence_var_name,
                    )*} => {
                        vec![
                            $(*$sequence_var_name,)*
                        ]
                    })*,
                    $(
                        ContainerKind::$enum_name {
                            $(
                                $sub_sequence_var,
                            )* ..
                        } => {
                            vec![
                                $(*$sub_sequence_var,)*
                            ]
                        }
                    )*
                }
            }
        }

        impl ContainerMut<'_> {
            pub fn delete(self) -> OwnedContainer {
                let kind = self.kind.clone();
                let parent_id = self.parent_id();
                let tree = self.tree;

                let owned = OwnedContainer(match kind {
                    $(ContainerKind::$variant_name {$(
                        $sequence_var_name,
                    )*} => {
                        let kind = OwnedContainerKind::$variant_name {
                            $($sequence_var_name: tree.get_sequence_mut($sequence_var_name).unwrap().clear(),)*
                        };

                        $(tree.sequences.remove($sequence_var_name);)*

                        kind
                    })*,
                    $(
                        ContainerKind::$enum_variant_name {
                            $(
                                $sub_sequence_var,
                            )* $enum_var_name
                        } => {
                            let kind = OwnedContainerKind::$enum_variant_name {
                                $($sub_sequence_var: tree.get_sequence_mut($sub_sequence_var).unwrap().clear(),)*$enum_var_name
                            };

                            $(tree.sequences.remove($sub_sequence_var);)*

                            kind
                        }
                    )*
                });

                let id = self.id;
                let mut parent = tree.get_sequence_mut(parent_id).unwrap();

                for (i, ch) in parent.children.iter().enumerate() {
                    if ch == &Child::Container(id) {
                        parent.children.remove(i);
                        break;
                    }
                }

                tree.containers.remove(id);

                owned
            }
        }
    };
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Brackets {
    /// Only starting bracket defined
    PartialBracketsStart,
    /// Only ending bracket defined
    PartialBracketsEnd,
    BracketsFull,
}

container_kind!(
    ::fraction([2]) -> Fraction {
        numerator, denominator,
    };

    // Scripts
    ::sub_script([1]) -> SubScript {
        sequence,
    };
    ::super_script([1]) -> SuperScript {
        sequence,
    };

    // Big operators
    ::sum([2]) -> Sum {
        upper_bound, variable_definition,
    };
    ::product([2]) -> Product {
        upper_bound, variable_definition,
    };

    // Brackets subtype
    enum brackets([1]) -> Brackets {
        bracket_type: Brackets,
        sequence: SequenceId,

        ::partial_brackets_start() -> PartialBracketsStart;
        ::partial_brackets_end() -> PartialBracketsEnd;
        ::brackets_full() -> BracketsFull;
    };

    /*
     * # Coming soon...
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
