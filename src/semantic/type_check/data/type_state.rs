use crate::parser::tree::data::node::Key;
use crate::semantic::symbol::data::btype::BType;

pub enum TypeState{
    Stable(BType),
    Integer(Key, bool),
    Float(Key),
    Bool(Key),
    Phi(Key),
}