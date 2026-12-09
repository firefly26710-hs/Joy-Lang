use crate::parser::tree::data::node::Key;
use crate::semantic::symbol::data::kind_src::source_info::LocateInfo;
use crate::semantic::symbol::StType::StType;
use crate::semantic::type_check::data::type_state::TypeState;

const VAR_PART_ALLOC_SIZE: usize = 128;
pub struct VariableSymbol {
    pub var_keys                 : Vec<Key>,
    pub var_type_states          : Vec<TypeState>,
    pub var_types                : Vec<StType>,
    pub locate                   : Vec<LocateInfo>,
    pub depths                   : Vec<u8>,
    
}

impl VariableSymbol {
    pub fn init() -> Self{
        Self{
            var_keys                 : Vec::with_capacity(VAR_PART_ALLOC_SIZE),
            var_type_states          : Vec::with_capacity(VAR_PART_ALLOC_SIZE),
            var_types                : Vec::with_capacity(VAR_PART_ALLOC_SIZE),
            locate                   : Vec::with_capacity(VAR_PART_ALLOC_SIZE),
            depths                   : Vec::with_capacity(VAR_PART_ALLOC_SIZE),
        }
    }
}