use crate::parser::tree::data::ast::NONE;
use crate::parser::tree::data::node::Key;
use crate::semantic::center::sema::Semantic;
use crate::semantic::symbol::data::typ::Type;
use crate::semantic::symbol::data::kind_src::source_kind::from_scope_kind_to_string;
use crate::semantic::type_check::data::type_state::TypeState;

impl Semantic {
    pub fn print_variable_symbol(&self) {
        println!("=========================Variable Symbol=========================");
        println!("Variable Name  |   Type    |  Depth  |  In Where | Scope_Id" );
        for (i, _) in self.v_symbol.var_keys.iter().enumerate() {


            let var_name_interval = &self.intervals[self.v_symbol.var_keys[i] as usize];
            let name_start = var_name_interval.start as usize;
            let name_end = var_name_interval.end as usize;
            let var_name = &self.input[name_start..name_end];
            let ty = &self.v_symbol.var_type_states[i];
            let var_type = &self.get_string(ty);
            let locate_data = &self.v_symbol.locate[i];
            let depth = self.v_symbol.depths[i];

            let fn_key = locate_data.fn_name;
            let (f_start, f_end) = self.intervals[fn_key as usize].get();
            let fn_name = &self.input[f_start..f_end];

            let scope_id= locate_data.scope_id;
            println!("{:>8}{:>15}{:>10}{:>13}{:>8}",
                var_name, var_type, depth, fn_name, scope_id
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
