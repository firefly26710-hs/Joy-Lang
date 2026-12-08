use crate::parser::tree::data::ast::NONE;
use crate::parser::tree::data::node::Key;
use crate::semantic::center::sema::Semantic;
use crate::semantic::symbol::data::typ::Type;
use crate::semantic::symbol::data::kind_src::source_kind::from_scope_kind_to_string;
use crate::semantic::type_check::data::type_state::TypeState;

impl Semantic {
    // pub fn type_mapping(&self, key: Key) -> Type {
    //     let (start, end) = self.intervals[key as usize].get();
    //     let str = &self.input[start..end];
    //     match str {
    //         "i8"   => Type::i8,
    //         "i16"  => Type::i16,
    //         "i32"  => Type::i32,
    //         "i64"  => Type::i64,
    //         "i128" => Type::i128,
    //         "f32"  => Type::f32,
    //         "f64"  => Type::f64,
    //         "bool" => Type::bool,
    //         "void" => Type::void,
    //         _ => unreachable!(),
    //     }
    // }

    pub fn print_variable_symbol(&self) {
        println!("=========================Variable Symbol=========================");
        println!("Variable Name   | Scope Name   |   Type    |  Depth  |  Kind  | In Where" );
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
            let var_type = &self.get_string(ty);
            let scope_data = &self.v_symbol.source_infos[i];
            let depth = scope_data.depth;
            let scope_kind = from_scope_kind_to_string(&scope_data.kind);
            println!(
                "{:>8}{:>19}{:>12}{:>8}{:>13}",
                var_name, source_name, var_type, depth, scope_kind
            );
        }
        println!("=================================================================");
    }

    fn get_string(&self, ty : &TypeState) -> String{
        match ty {
            TypeState::UndefInt(_, _) => "integer",
            TypeState::UndefFlt(_) => "float",
            TypeState::Bool(_) => "bool",
            TypeState::Phi(_) => "phi",
            TypeState::SpcType(key) => {
                let(start, end) = self.intervals[*key as usize].get();
                &self.input[start..end]
            }
            TypeState::DefType(ty) => match ty{
                Type::i8   => "i8",
                Type::i16  => "i16",
                Type::i32  => "i32",
                Type::i64  => "i64",
                Type::i128 => "i128",
                Type::f32  => "f32",
                Type::f64  => "f64",
                Type::bool => "bool",
                Type::void => "void",
                _ => unreachable!()
            }
        }.to_string()
    }


}
