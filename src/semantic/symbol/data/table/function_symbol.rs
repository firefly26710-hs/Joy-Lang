use crate::parser::tree::data::node::Key;
use crate::semantic::symbol::data::typ::Type;
use crate::semantic::symbol::data::kind_src::source_info::SourceInfo;
use crate::semantic::symbol::StType::StType;

#[derive(Debug)]
pub struct FunctionSymbol{
    pub func_keys    : Vec<Key>,
    pub ret_types    : Vec<StType>,
    pub src_name_keys: Vec<Key>,
    pub src_infos    : Vec<SourceInfo> ,

}

impl FunctionSymbol{
    pub fn init() -> Self{
        Self{
            func_keys       : Vec::with_capacity(64),
            ret_types       : Vec::with_capacity(64),
            src_infos: Vec::with_capacity(64),
            src_name_keys: Vec::with_capacity(64),
        }
    }
}