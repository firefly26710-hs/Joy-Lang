use crate::lexer::tokenizer::source::interval::Interval;
use crate::parser::tree::data::node::Key;
use crate::semantic::symbol::data::ty::Type;
#[derive(Debug)]
pub struct StructSymbol{
    pub name_keys  : Vec<Key>,
    pub range      : Vec<Interval>,
    pub p_names    : Vec<Key>,
    pub p_types    : Vec<Type>,
}

impl StructSymbol{
    pub fn init() -> Self{
        Self{
            name_keys : Vec::with_capacity(64),
            range     : Vec::with_capacity(64),
            p_names   : Vec::with_capacity(192),
            p_types   : Vec::with_capacity(192)
        }
    }
}