#[derive(Debug, Clone, PartialEq)]
pub enum LocateKind {
    Fn,
    Global,
    //Struct,
    Local,
    //todo ? enum
}

pub fn from_scope_kind_to_string(kind: &LocateKind) -> String {
    match kind {
        LocateKind::Fn => "Fn",
        LocateKind::Global => "Global",
        //LocateKind::Struct => "Struct",
        LocateKind::Local => "Local",
    }
    .to_string()
}
