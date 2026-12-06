use crate::parser::tree::data::ast::NONE;
use crate::parser::tree::data::node::Key;
use crate::semantic::center::sema::Semantic;
use crate::semantic::diagnostic::logic::error_handling::type_issue_handling::from_type_to_string;
use crate::semantic::symbol::data::kind_src::source_kind::from_scope_kind_to_string;
use crate::semantic::symbol::data::btype::BType;
use crate::semantic::symbol::data::ty::Type;

impl Semantic {
    pub fn type_mapping(&self, key: Key) -> BType {
        let (start, end) = self.intervals[key as usize].get();
        let str = &self.input[start..end];
        match str {
            "i8"   => BType::i8,
            "i16"  => BType::i16,
            "i32"  => BType::i32,
            "i64"  => BType::i64,
            "i128" => BType::i128,
            "f32"  => BType::f32,
            "f64"  => BType::f64,
            "bool" => BType::bool,
            "void" => BType::void,
            _ => unreachable!(),
        }
    }

    pub fn print_variable_symbol(&self) {
        println!("=========================Variable Symbol=========================");
        println!("Variable Name   | Scope Name   |   Type    | Depth   | ScopeKind ");
        for (i, _) in self.v_symbol.var_keys.iter().enumerate() {
            let source_name_key = self.v_symbol.name_keys[i];
            let source_name = if source_name_key == NONE{
                "No Name"
            }else{
                let (start, end) = self.intervals[source_name_key as usize].get();
                &self.input[start..end]
            };


            let var_name_interval = &self.intervals[self.v_symbol.var_keys[i] as usize];
            let name_start = var_name_interval.start as usize;
            let name_end = var_name_interval.end as usize;
            let var_name = &self.input[name_start..name_end];
            let ty = &self.v_symbol.var_types[i];
            let var_type = &from_type_to_string(*ty);
            let scope_data = &self.v_symbol.source_infos[i];
            let depth = scope_data.depth;
            let scope_kind = from_scope_kind_to_string(&scope_data.kind);
            println!(
                "{:>8}{:>19}{:>12}{:>8}{:>15}",
                var_name, source_name, var_type, depth, scope_kind
            );
        }
        println!("=================================================================");
    }
}
