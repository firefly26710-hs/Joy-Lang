use crate::parser::tree::data::node::Key;
use crate::semantic::symbol::data::kind_src::source_info::LocateInfo;
use crate::semantic::type_check::data::type_state::TypeState;

const VAR_PART_ALLOC_SIZE: usize = 128;
pub struct VariableSymbol {
    pub var_keys                 : Vec<Key>,
    pub var_types                : Vec<TypeState>,
    pub locate                   : Vec<LocateInfo>,
    pub depths                   : Vec<u8>,
    //pub name_keys                : Vec<Key>,
}

impl VariableSymbol {
    pub fn init() -> Self{
        Self{
            var_keys                 : Vec::with_capacity(VAR_PART_ALLOC_SIZE),
            var_types                : Vec::with_capacity(VAR_PART_ALLOC_SIZE),
            locate                   : Vec::with_capacity(VAR_PART_ALLOC_SIZE),
            depths                   : Vec::with_capacity(VAR_PART_ALLOC_SIZE),
            //name_keys                : Vec::with_capacity(VAR_PART_ALLOC_SIZE),
        }
    }
}