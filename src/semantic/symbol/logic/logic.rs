use crate::lexer::tokenizer::source::interval::Interval;
use crate::parser::tree::data::ast::{NONE, NodeIdx};
use crate::parser::tree::data::node::Key;
use crate::semantic::center::sema::Semantic;
use crate::semantic::diagnostic::logic::error_handling::type_issue_handling::from_type_to_string;
use crate::semantic::symbol::data::source_kind::{SourceKind, from_scope_kind_to_string};
use crate::semantic::symbol::data::ty::Type;
use crate::semantic::symbol::data::var_info::VarInfo;
use crate::semantic::type_check::data::type_state::TypeState;

impl Semantic {
    pub fn assign_function(&mut self, func_idx: NodeIdx) {
        if func_idx == NONE{return;}
        let node = &self.nodes[func_idx as usize];
        let (start, end) = (node.start as usize, (node.start + node.len as u32) as usize);
        let name_node = self.edges[start..=end][0];
        let name_key = self.nodes[name_node as usize].key;
        if !self.f_symbol.func_keys.is_empty() {
            let len = self.f_symbol.func_keys.len();
            for i in 0..len {
                let cur_func_key = self.f_symbol.func_keys[i] as usize;
                let (name_start, name_end) = self.intervals[name_key as usize].get();
                let (cur_name_start, cur_name_end) = self.intervals[cur_func_key].get();

                let name_str = &self.input[name_start..name_end];
                let cur_name_str = &self.input[cur_name_start..cur_name_end];
                if name_str == cur_name_str {
                   self.error_duplicate_function_name(name_key);
                    return;
                }
            }
        }

        self.f_symbol.func_keys.push(name_key);
    }

    pub fn look_up_ret_type(&self, func_key : Key) -> &Type{
        let len = self.f_symbol.func_keys.len();
        for i in 0..len{
            let curr_key = self.f_symbol.func_keys[i];
            if self.matches_str(func_key, curr_key){
                return &self.f_symbol.ret_types[i];
            }
        }
        unreachable!()
    }

    pub fn check_function_call_type(&mut self, name_key: Key, range: [usize; 2], depth: u8) {


        let name_interval = &self.intervals[name_key as usize];
        let name_start = name_interval.start as usize;
        let name_end = name_interval.end as usize;

        let len = self.v_symbol.var_types.len();

        let mut param_start = 0;
        for i in 0..len {

            let scope_kind = &self.v_symbol.var_scopes[i].kind;
            if !matches!(scope_kind, SourceKind::Fn)
                || matches!(scope_kind, SourceKind::Local | SourceKind::Global)
            {
                continue;
            }

            let cur_func_interval = &self.v_symbol.scope_name_intervals[i];
            let start = cur_func_interval.start as usize;
            let end = cur_func_interval.end as usize;

            let bytes = self.input[name_start..name_end].as_bytes();
            let cur_bytes = &self.v_symbol.name_buf[start..=end];

            if bytes == cur_bytes {
                param_start = i;
                break;
            }
        }

        let expr_idxs = &self.edges[range[0]..=range[1]][1..];
        let param_number = expr_idxs.len();
        let mut param_count = 0;
        for i in param_start..len {
            let scope_kind = &self.v_symbol.var_scopes[i].kind;
            if !matches!(scope_kind, SourceKind::Fn) {
                break;
            }

            param_count += 1;
            if param_number < param_count {
                panic!("Out of Param Number");
            }
            let expr_idx = self.edges[range[0]..=range[1]][1 + i];
            let param_type = &self.v_symbol.var_types[i].clone();
            self.type_check(param_type, expr_idx, depth);

        }
    }

    pub fn is_function_exist(&self, func_key: Key) -> bool {
        let len = self.f_symbol.func_keys.len();
        for i in 0..len {
            let curr_func_key = self.f_symbol.func_keys[i];
            if self.matches_str(func_key, curr_func_key) {
                return true;
            }
        }
        false
    }

    pub fn symbol_insert_function(&mut self, func_key: Key, ret_type: Type) {
        for i in 0..self.f_symbol.func_keys.len() {
            if self.f_symbol.func_keys[i] == func_key {
                self.f_symbol.ret_types.push(ret_type.clone());
                return;
            }
        }
        panic!("No find this function");
    }

    pub fn is_var_exist(&self, var_key : Key, var_depth : u8) -> bool{
        let len = self.v_symbol.var_keys.len();
        for i in (0..len).rev(){
            let cur_var_key = self.v_symbol.var_keys[i];
            let cur_var_depth = self.v_symbol.var_scopes[i].depth;
            if self.matches_str(var_key, cur_var_key) && var_depth >= cur_var_depth{
                return true;
            }

        }
        false
    }

    pub fn look_up_var_type(&mut self, var_key: Key, var_depth: u8) -> TypeState {
        let len = self.v_symbol.var_keys.len();
        for i in (0..len).rev() {
            let cur_depth = self.v_symbol.var_scopes[i].depth;
            if self.matches_str(var_key, self.v_symbol.var_keys[i]) && var_depth >= cur_depth {
                let ty = &self.v_symbol.var_types[i];
                return TypeState::Stable(ty.clone());
            }
        }
        self.error_variable_not_in_this_scope(var_key);
        TypeState::Phi(var_key)
    }

    pub fn symbol_insert_variable(
        &mut self,
        var_key: Key,
        var_ty: Type,
        scope_kind: SourceKind,
        scope_name_key: Key,
        cur_depth: u8,
    ) {
        self.v_symbol.var_keys.push(var_key);
        self.v_symbol.var_types.push(var_ty);
        self.v_symbol
            .var_scopes
            .push(VarInfo::new(scope_kind, cur_depth));

        let name_interval = if scope_name_key != NONE {
            let interval = &self.intervals[scope_name_key as usize];
            let start = interval.start as usize;
            let end = interval.end as usize;
            let bytes = self.input[start..end].as_bytes();
            let byte_start = self.v_symbol.name_buf.len();
            self.v_symbol.name_buf.extend_from_slice(bytes);
            let byte_end = self.v_symbol.name_buf.len() - 1;
            Interval::new(byte_start as u32, byte_end as u32)
        } else {
            Interval::new(NONE, NONE)
        };

        self.v_symbol.scope_name_intervals.push(name_interval);
    }

    pub fn type_mapping(&self, key: Key) -> Type {

        let (start, end) = self.intervals[key as usize].get();
        let str = &self.input[start..end];
        match str {
            "i8" => Type::i8,
            "i16" => Type::i16,
            "i32" => Type::i32,
            "i64" => Type::i64,
            "i128" => Type::i128,
            "f32" => Type::f32,
            "f64" => Type::f64,
            "bool" => Type::bool,
            "void" => Type::void,
            _ => unreachable!(),
        }
    }

    pub fn print_variable_symbol(&self) {
        println!("=========================Variable Symbol=========================");
        println!("Variable Name   | Scope Name   |   Type    | Depth   | ScopeKind ");
        for (i, _) in self.v_symbol.var_keys.iter().enumerate() {
            let scope_name_interval = &self.v_symbol.scope_name_intervals[i];
            let name_start = scope_name_interval.start;
            let name_end = scope_name_interval.end;
            let scope_name = if name_start == NONE && name_end == NONE {
                "No Name"
            } else {
                let bytes = &self.v_symbol.name_buf[name_start as usize..=name_end as usize];
                str::from_utf8(bytes).unwrap()
            };

            let var_name_interval = &self.intervals[self.v_symbol.var_keys[i] as usize];
            let name_start = var_name_interval.start as usize;
            let name_end = var_name_interval.end as usize;
            let var_name = &self.input[name_start..name_end];
            let var_type = from_type_to_string(&self.v_symbol.var_types[i]);
            let scope_data = &self.v_symbol.var_scopes[i];
            let depth = scope_data.depth;
            let scope_kind = from_scope_kind_to_string(&scope_data.kind);
            println!(
                "{:>8}{:>19}{:>12}{:>8}{:>15}",
                var_name, scope_name, var_type, depth, scope_kind
            );
        }
        println!("=================================================================");
    }
}
