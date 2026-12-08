use crate::semantic::symbol::data::kind_src::source_kind::LocateKind;
#[derive(Debug, Clone, PartialEq)]

pub struct LocateInfo {
    pub kind   : LocateKind,
    pub depth  : u8
}

impl LocateInfo {
    pub fn new(kind: LocateKind, depth : u8) -> Self{

        Self{
            kind,
            depth
        }
    }

}