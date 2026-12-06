use crate::parser::tree::data::node::Key;
use crate::semantic::symbol::data::btype::Type;
#[derive(Debug, Clone, PartialEq, Copy)]
pub enum TypeState{
    Stable(Type),
    Integer(Key, bool),
    Float(Key),
    Bool(Key),
    Phi(Key),
}

impl TypeState{
    pub fn get_type(&self) -> Type{
        match self{
            TypeState::Stable(ty) => *ty,
            _ => unreachable!()
        }
    }
}