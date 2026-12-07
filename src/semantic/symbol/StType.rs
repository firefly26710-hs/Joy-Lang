use crate::parser::tree::data::node::Key;
use crate::semantic::diagnostic::logic::error_handling::type_issue_handling::from_btype_to_string;
use crate::semantic::symbol::data::typ::Type;
use crate::semantic::type_check::data::type_state::TypeState;

#[derive(Debug, Copy, Clone)]
pub enum StType{
    BType(Type),
    SType(Key)
}

impl StType{
    pub fn as_type_state(&self) -> TypeState{
        match self{
            StType::BType(ty) => TypeState::DefType(*ty),
            StType::SType(key) => TypeState::SpcType(*key)
        }


    }
}



