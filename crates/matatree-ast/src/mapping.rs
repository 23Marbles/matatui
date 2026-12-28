use std::{
    collections::HashMap,
    ops::{Deref, DerefMut},
};

use crate::{value::Value, variable::VariableIdent};

#[derive(Debug, thiserror::Error, Clone, PartialEq, Eq, Hash)]
pub enum MappingError {
    #[error("the mapping for variable `{}` already exists", .0.char_ident())]
    AlreadyExists(VariableIdent),
    #[error("the mapping for variable `{}` already exists in the borrowed map", .0.char_ident())]
    AlreadyExistsBorrowed(VariableIdent),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mapping(HashMap<VariableIdent, Value>);

#[derive(Clone, Debug, PartialEq, Eq)]
enum Parent<'a> {
    Owned(&'a Mapping),
    Ref(&'a MappingRef<'a>),
}

impl Parent<'_> {
    fn contains_key(&self, k: &VariableIdent) -> bool {
        match self {
            Parent::Owned(mapping) => mapping.0.contains_key(k),
            Parent::Ref(mapping_ref) => mapping_ref.contains_key(k),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MappingRef<'a> {
    // These two fields must remain disjoint maps
    borrowed: Parent<'a>,
    owned: Option<Mapping>,
}

impl<'a> MappingRef<'a> {
    pub fn descend(&'a self) -> Self {
        Self {
            borrowed: Parent::Ref(self),
            owned: None,
        }
    }
}

pub struct TempMapping<'a, 'b>(&'a mut MappingRef<'b>, VariableIdent);

impl<'a, 'b> TempMapping<'a, 'b> {
    pub fn new(
        mapping: &'a mut MappingRef<'b>,
        ident: VariableIdent,
        value: Value,
    ) -> Result<Self, MappingError> {
        if mapping.borrowed.contains_key(&ident) {
            return Err(MappingError::AlreadyExistsBorrowed(ident));
        };
        if mapping
            .owned
            .as_ref()
            .is_some_and(|m| m.0.contains_key(&ident))
        {
            return Err(MappingError::AlreadyExists(ident));
        };

        mapping
            .owned
            .get_or_insert(Mapping(HashMap::with_capacity(1)))
            .0
            .insert(ident.clone(), value);

        Ok(TempMapping(mapping, ident))
    }

    #[inline(always)]
    pub fn mapping_ref(&self) -> &MappingRef<'_> {
        self.0
    }

    #[inline(always)]
    pub fn assign_value(&mut self, value: Value) {
        *self.deref_mut() = value
    }
}

impl DerefMut for TempMapping<'_, '_> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.0
            .owned
            .as_mut()
            .expect("inserted on creation")
            .0
            .get_mut(&self.1)
            .expect("inserted on creation")
    }
}

impl Deref for TempMapping<'_, '_> {
    type Target = Value;

    fn deref(&self) -> &Self::Target {
        self.0
            .owned
            .as_ref()
            .expect("inserted on creation")
            .0
            .get(&self.1)
            .expect("inserted on creation")
    }
}

impl Drop for TempMapping<'_, '_> {
    fn drop(&mut self) {
        let Some(Mapping(map)) = self.0.owned.as_mut() else {
            return;
        };

        map.remove(&self.1);
    }
}

impl MappingRef<'_> {
    fn contains_key(&self, k: &VariableIdent) -> bool {
        self.borrowed.contains_key(k) || self.owned.as_ref().is_some_and(|m| m.0.contains_key(k))
    }
}

impl<'b> MappingRef<'b> {
    pub fn with_temp_mapping<'a>(
        &'a mut self,
        ident: VariableIdent,
        value: Value,
    ) -> Result<TempMapping<'a, 'b>, MappingError> {
        TempMapping::new(self, ident, value)
    }
}
