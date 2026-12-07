use crate::parser::tree::data::node::Key;
use crate::semantic::symbol::data::typ::Type;
use crate::semantic::symbol::StType::StType;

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
    pub fn as_st_type(&self) -> StType{
        match self{
            TypeState::DefType(ty) => StType::BType(*ty),
            TypeState::SpcType(key) => StType::SType(*key),
            TypeState::UndefInt(_, _)     => StType::BType(Type::i32),
            TypeState::UndefFlt(_)        => StType::BType(Type::f64),
            _ => unreachable!()
        }
    }
}