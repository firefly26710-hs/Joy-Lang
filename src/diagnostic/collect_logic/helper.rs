use crate::diagnostic::diag_logic::type_issue_handling::from_btype_to_string;
use crate::semantic::symbol::st_type::StType;
use crate::semantic::center::sema::Semantic;
use crate::semantic::symbol::data::typ::Type;

impl Semantic{
    pub fn as_string(&self, op_key: usize) -> String {
        let interval = &self.intervals[op_key];
        let start = interval.start as usize;
        let end = interval.end as usize;
        let str = &self.input[start..end];

        str.to_string()
    }

    pub fn from_type_to_string(&self, ty: StType) -> String {
        match ty {
            StType::BType(ty) => from_btype_to_string(ty),
            StType::SType(key) => {
                let (start, end) = self.intervals[key as usize].get();
                self.input[start..end].to_string()
            }
        }
    }
}