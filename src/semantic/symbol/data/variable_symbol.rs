use crate::lexer::tokenizer::source::interval::Interval;
use crate::parser::tree::data::node::Key;
use crate::semantic::symbol::data::ty::Type;
use crate::semantic::symbol::data::var_info::VarInfo;

const VAR_PART_ALLOC_SIZE: usize = 128;
pub struct VariableSymbol {
    pub var_keys                 : Vec<Key>,
    pub var_types                : Vec<Type>,
    pub var_scopes               : Vec<VarInfo>,
    pub scope_name_intervals     : Vec<Interval>,
    pub name_buf                 : Vec<u8>
}

impl VariableSymbol {
    pub fn init() -> Self{
        Self{
            var_keys                 : Vec::with_capacity(VAR_PART_ALLOC_SIZE),
            var_types                : Vec::with_capacity(VAR_PART_ALLOC_SIZE),
            var_scopes               : Vec::with_capacity(VAR_PART_ALLOC_SIZE),
            scope_name_intervals     : Vec::with_capacity(VAR_PART_ALLOC_SIZE),
            name_buf                 : Vec::with_capacity(2048)
        }
    }
}