use crate::parser::tree::data::node::Key;
use crate::semantic::symbol::data::btype::BType;
#[repr(C)]
pub union Type{
    BType : BType,
    SType : Key
}