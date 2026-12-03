use crate::semantic::symbol::data::kind_src::source_kind::SourceKind;
#[derive(Debug, Clone, PartialEq)]

pub struct SourceInfo {
    pub kind   : SourceKind,
    pub depth  : u8
}

impl SourceInfo {
    pub fn new(kind: SourceKind, depth : u8) -> Self{

        Self{
            kind,
            depth
        }
    }

}