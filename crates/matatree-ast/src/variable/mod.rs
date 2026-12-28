use crate::{node::node_view::AstTreeOwned, value::Value};

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct VariableIdent {
    identifier: char,
    sub_script: SubScriptIdent,
}

impl VariableIdent {
    pub fn new_char(ch: char) -> Self {
        Self {
            identifier: ch,
            sub_script: SubScriptIdent::None,
        }
    }

    pub fn char_ident(&self) -> char {
        self.identifier
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Index {
    Variable(Box<AstTreeOwned>),
    Const(Box<Value>),
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum SubScriptIdent {
    None,
    Index(Index),
    Specifier(String),
}
