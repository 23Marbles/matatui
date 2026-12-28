use crate::node::node_view::AstTreeOwned;

#[derive(Debug, thiserror::Error)]
pub enum SimplifyError {}

impl AstTreeOwned {
    pub fn simplify(&mut self) -> Result<(), SimplifyError> {
        todo!("Implement simplify")
    }
}
