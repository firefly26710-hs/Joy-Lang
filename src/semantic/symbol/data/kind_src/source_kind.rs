#[derive(Debug, Clone, PartialEq)]
pub enum SourceKind {
    Fn,
    Local,
    Global,
    Struct
    //todo ? enum
}

pub fn from_scope_kind_to_string(kind : &SourceKind) -> String{
    match kind {
        SourceKind::Fn => "Fn",
        SourceKind::Local => "Local",
        SourceKind::Global => "Global",
        SourceKind::Struct => "Struct",
    }.to_string()
}