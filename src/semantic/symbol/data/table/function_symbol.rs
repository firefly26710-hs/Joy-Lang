use crate::lexer::tokenizer::source::interval::Interval;
use crate::parser::tree::data::node::Key;
use crate::semantic::symbol::StType::StType;

#[derive(Debug)]
pub struct FunctionSymbol{
    pub func_keys    : Vec<Key>,
    pub ret_types    : Vec<StType>,
    pub range        : Vec<Interval>,
    pub args_type    : Vec<StType>,
    pub src_name_keys: Vec<Key>,

}

impl FunctionSymbol{
    pub fn init() -> Self{
        Self{
            func_keys       : Vec::with_capacity(64),
            ret_types       : Vec::with_capacity(64),
            src_name_keys   : Vec::with_capacity(64),
            range           : Vec::with_capacity(64),
            args_type       : Vec::with_capacity(64),
        }
    }
}