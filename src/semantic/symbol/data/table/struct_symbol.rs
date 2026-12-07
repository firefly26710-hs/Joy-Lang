use crate::lexer::tokenizer::source::interval::Interval;
use crate::parser::tree::data::node::Key;
use crate::semantic::symbol::data::typ::Type;
use crate::semantic::symbol::StType::StType;

pub struct StructSymbol{
    pub name_keys  : Vec<Key>,
    pub range      : Vec<Interval>,
    pub m_names    : Vec<Key>,
    pub m_types    : Vec<StType>,
}

impl StructSymbol{
    pub fn init() -> Self{
        Self{
            name_keys : Vec::with_capacity(64),
            range     : Vec::with_capacity(64),
            m_names: Vec::with_capacity(192),
            m_types: Vec::with_capacity(192)
        }
    }
}