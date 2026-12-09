use crate::lexer::tokenizer::source::interval::Interval;
use crate::parser::tree::data::ast::NONE;
use crate::parser::tree::data::node::Key;
use crate::semantic::center::sema::Semantic;
use crate::semantic::symbol::data::typ::Type;
use crate::semantic::symbol::StType::StType;
use crate::semantic::type_check::data::type_state::TypeState;

impl Semantic {
    pub fn analyze_function(&mut self, func_idx: usize) {
        self.cur_fn_id += 1;

        let node = &self.nodes[func_idx];
        let (start, end) = node.usize_get();
        let edges = &self.edges[start..=end];
        let has_param = edges.len() > 3;
        let len = edges.len();

        let name_idx = edges[0] as usize;
        let fn_name_key = self.nodes[name_idx].key;
        self.cur_fn = fn_name_key;
        
        let ret_type_idx = edges[len - 2] as usize;
        let ret_type_key = self.nodes[ret_type_idx].key;
        let ret_type = self.trans_to_st_type(ret_type_key);
        self.symbol_insert_function(fn_name_key, ret_type);

        let t_start = self.f_symbol.args_type.len();

        if has_param {
            let param_count = (len - 3) / 2;
            self.scope_id += 1;
            for i in 0..param_count {
                let param_idx = self.edges[start..=end][1 + 2 * i] as usize;
                let type_idx = self.edges[start..=end][2 + 2 * i] as usize;

                let param_key = self.nodes[param_idx].key;
                let type_key = self.nodes[type_idx].key;
                let param_type = self.trans_to_st_type(type_key);
                self.f_symbol.args_type.push(param_type);

                self.symbol_insert_variable(
                    param_key,
                    param_type.as_type_state(),
                    fn_name_key,
                    self.scope_id,
                    1
                )
            }
            self.scope_id -= 1;
        }

        let t_end = self.f_symbol.args_type.len();
        if t_start == t_end{
            self.f_symbol.range.push(Interval::new(NONE, NONE));
        }else{
            self.f_symbol.range.push(Interval::new(t_start as u32, t_end  as u32))
        }
        self.fn_name_key = fn_name_key;
        let scope_idx = self.edges[start..=end][len - 1];
        self.analyze_scope(scope_idx, 1);
        
        
        if matches!(ret_type ,StType::BType(Type::void)){
            return;
        }else{
            if !self.is_last_type_ret(scope_idx) && !self.is_branch_type_ret(scope_idx){
                self.error_no_void_no_ret(ret_type_key, &ret_type);
            }
        }
    }

    pub fn analyze_fn_call(&mut self, call_idx: usize, depth: u8) -> TypeState{
        let node = &self.nodes[call_idx];
        let(start, end) = node.usize_get();
        let edge = &self.edges[start..=end];


        let name_node_idx = edge[0] as usize;
        let name_key = self.nodes[name_node_idx].key;
        if !self.is_function_exist(name_key) {
            self.error_function_not_found(name_key);
            return TypeState::Phi(name_key);
        }
        

        let range = [start, end];
        self.check_function_call_type(range, name_key,  depth);

        let ret_type = *self.look_up_ret_type(name_key);
        if matches!(ret_type, StType::BType(Type::phi)){
            return TypeState::Phi(name_key)
        }
        ret_type.as_type_state()

    }

    pub fn analyze_print(&mut self, print_idx : usize,  depth : u8){
        let node = &self.nodes[print_idx];
        let(start, end) = node.usize_get();
        let edge = &self.edges[start..=end];

        let type_key = self.nodes[edge[0] as usize].key;
        let ty = &self.trans_to_st_type(type_key);

        let expr_idx = edge[1];
        self.type_check(ty, expr_idx,  depth);

    }


}
