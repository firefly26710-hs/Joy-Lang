use crate::parser::tree::data::node::Key;
#[derive(Debug, Clone, PartialEq)]

pub struct LocateInfo {
    pub fn_name : Key,
    pub scope_id: Key
}

impl LocateInfo {
    pub fn new(fn_name : Key, scope_id : u32) -> Self{

        Self{
            fn_name,
            scope_id
        }
    }

}