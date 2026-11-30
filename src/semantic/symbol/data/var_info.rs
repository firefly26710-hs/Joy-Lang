use crate::semantic::symbol::data::source_kind::SourceKind;
#[derive(Debug, Clone, PartialEq)]

pub struct VarInfo {
    pub kind   : SourceKind,
    pub depth  : u8
}

impl VarInfo {
    pub fn new(kind: SourceKind, depth : u8) -> Self{

        Self{
            kind,
            depth
        }
    }

}