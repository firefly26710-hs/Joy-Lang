use crate::lexer::tokenizer::source::interval::Interval;
use crate::parser::tree::data::node::Key;
use crate::semantic::symbol::data::kind_src::source_info::SourceInfo;
use crate::semantic::symbol::data::ty::Type;
#[derive(Debug)]
pub struct FunctionSymbol{
    pub func_keys    : Vec<Key>,
    pub ret_types    : Vec<Type>,
    pub name_keys    : Vec<Key>,
    pub source_infos : Vec<SourceInfo> ,

}

impl FunctionSymbol{
    pub fn init() -> Self{
        Self{
            func_keys       : Vec::with_capacity(64),
            ret_types       : Vec::with_capacity(64),
            source_infos    : Vec::with_capacity(64),
            name_keys       : Vec::with_capacity(64),
        }
    }
}