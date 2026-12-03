use crate::lexer::tokenizer::source::interval::Interval;
use crate::parser::tree::data::node::Key;
use crate::semantic::symbol::data::kind_src::source_info::SourceInfo;
use crate::semantic::symbol::data::ty::Type;

const VAR_PART_ALLOC_SIZE: usize = 128;
pub struct VariableSymbol {
    pub var_keys                 : Vec<Key>,
    pub var_types                : Vec<Type>,
    pub source_infos             : Vec<SourceInfo>,
    pub name_keys                : Vec<Key>,
}

impl VariableSymbol {
    pub fn init() -> Self{
        Self{
            var_keys                 : Vec::with_capacity(VAR_PART_ALLOC_SIZE),
            var_types                : Vec::with_capacity(VAR_PART_ALLOC_SIZE),
            source_infos             : Vec::with_capacity(VAR_PART_ALLOC_SIZE),
            name_keys                : Vec::with_capacity(VAR_PART_ALLOC_SIZE),
        }
    }
}