use crate::parser::tree::data::ast::{NONE, NodeIdx};
use crate::parser::tree::data::node::Key;
use crate::semantic::center::sema::Semantic;
use crate::semantic::symbol::st_type::StType;

impl Semantic {
    pub fn assign_function(&mut self, func_idx: NodeIdx) {
        if func_idx == NONE {
            return;
        }
        let node = &self.nodes[func_idx as usize];
        let (start, end) = (node.start as usize, (node.start + node.len as u32) as usize);
        let name_node = self.edges[start..=end][0];
        let name_key = self.nodes[name_node as usize].key;
        if !self.f_symbol.func_keys.is_empty() {
            let len = self.f_symbol.func_keys.len();
            for i in 0..len {
                let cur_func_key = self.f_symbol.func_keys[i];
                if self.matches_str(name_key, cur_func_key) {
                    self.error_duplicate_function_name(name_key as usize);
                    return;
                }
            }
        }

        self.f_symbol.func_keys.push(name_key);
    }

    pub fn look_up_ret_type(&self, func_key: Key) -> &StType {
        let len = self.f_symbol.func_keys.len();
        for i in 0..len {
            let curr_key = self.f_symbol.func_keys[i];
            if self.matches_str(func_key, curr_key) {
                return &self.f_symbol.ret_types[i];
            }
        }
        unreachable!()
    }

    pub fn check_function_call_type(&mut self, range: [usize; 2], fn_name_key: Key, depth: u8) {
        let expr_idxes = &self.edges[range[0]..=range[1]][1..];
        let expr_number = expr_idxes.len();

        let mut actual_number = 0;
        for i in 0..self.f_symbol.func_keys.len() {
            let key = self.f_symbol.func_keys[i];
            if self.matches_str(fn_name_key, key) {
                let (t_start, t_end) = self.f_symbol.range[i].get();
                if t_start == t_end {
                    if expr_number > 0 {
                        self.error_argc_number(
                            fn_name_key as usize, 0, expr_number
                        )
                    }
                    break;
                }
                for j in 0..self.f_symbol.args_type[t_start..t_end].len() {
                    if j == expr_number {
                        self.error_argc_number(
                            fn_name_key as usize, j, expr_number + 1
                        );
                        break;
                    }
                    let expr_idx = self.edges[range[0]..=range[1]][1 + j];
                    let arg_type = self.f_symbol.args_type[t_start..t_end][j];
                    self.type_check(&arg_type, expr_idx, depth);
                }
                actual_number = self.f_symbol.args_type[t_start..t_end].len()
            }
        }

        if actual_number < expr_number{
            self.error_argc_number(
                fn_name_key as usize, actual_number, expr_number
            )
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
}
