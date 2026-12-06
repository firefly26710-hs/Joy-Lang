use crate::parser::tree::data::node::Key;
use crate::semantic::symbol::data::btype::BType;
use crate::semantic::symbol::data::kind_src::source_info::SourceInfo;
use crate::semantic::symbol::data::ty::Type;

pub struct FunctionSymbol{
    pub func_keys    : Vec<Key>,
    pub ret_types    : Vec<BType>,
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