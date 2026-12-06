use crate::parser::tree::data::node::Key;
use crate::semantic::symbol::data::btype::Type;
#[derive(Debug, Clone, PartialEq, Copy)]
pub enum TypeState{
    DefType(Type),
    UndefInt(Key, bool),
    UndefFlt(Key),
    Bool(Key),
    Phi(Key),
    SpcType(Key),
}

impl TypeState{
    pub fn get_type(&self) -> Type{
        match self{
            TypeState::DefType(ty) => *ty,
            _ => unreachable!()
        }
    }
}