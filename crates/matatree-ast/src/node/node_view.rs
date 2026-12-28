use std::marker::PhantomData;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct AstTree<'a> {
    _placeholder: PhantomData<&'a ()>,
}

impl AstTree<'_> {
    pub fn to_owned(&self) -> AstTreeOwned {
        AstTreeOwned {}
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct AstTreeOwned {}

impl AstTreeOwned {
    pub fn as_ref(&self) -> AstTree<'_> {
        AstTree {
            _placeholder: PhantomData,
        }
    }
}
