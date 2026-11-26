#[derive(Debug, Clone, PartialEq)]
pub enum SourceKind {
    Fn,
    Local,
    Global,
    //todo ? struct enum
}

pub fn from_scope_kind_to_string(kind : &SourceKind) -> String{
    match kind {
        SourceKind::Fn => "Fn",
        SourceKind::Local => "Local",
        SourceKind::Global => "Global",
    }.to_string()
}