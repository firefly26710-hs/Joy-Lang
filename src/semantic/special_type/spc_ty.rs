use crate::semantic::symbol::data::kind_src::source_kind::SourceKind;

pub struct SpecialTypeCollector{
    pub types : Vec<u32>,
    pub kind  : Vec<SourceKind>
}


impl SpecialTypeCollector{
    pub fn init() -> Self{
        Self{
            types : Vec::with_capacity(64),
            kind  : Vec::with_capacity(64),
        }
    }
}