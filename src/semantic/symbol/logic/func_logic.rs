use crate::parser::tree::data::ast::{NONE, NodeIdx};
use crate::parser::tree::data::node::Key;
use crate::semantic::center::sema::Semantic;
use crate::semantic::symbol::data::kind_src::source_info::SourceInfo;
use crate::semantic::symbol::data::kind_src::source_kind::SourceKind;
use crate::semantic::symbol::data::typ::Type;
use crate::semantic::symbol::StType::StType;

impl Semantic{
    pub fn assign_function(&mut self, func_idx: NodeIdx, kind : SourceKind, src_name_key : Key, depth : u8) {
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
        self.f_symbol.src_infos.push(SourceInfo::new(kind, depth));
        self.f_symbol.src_name_keys.push(src_name_key);

    }

    pub fn look_up_ret_type(&self, func_key : Key) -> &StType {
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

            let scope_kind = &self.v_symbol.source_infos[i].kind;
            if !matches!(scope_kind, SourceKind::Fn)
                || matches!(scope_kind, SourceKind::Local | SourceKind::Global)
            {
                continue;
            }

            let src_name_key = self.v_symbol.name_keys[i];

            let input = &self.input[name_start..name_end];
            let (b_start, b_end) = self.intervals[src_name_key as usize].get();
            let cur_str = &self.input[b_start..b_end];

            if input == cur_str {
                param_start = i;
                break;
            }
        }

        let expr_idxs = &self.edges[range[0]..=range[1]][1..];
        let param_number = expr_idxs.len();
        let mut param_count = 0;
        for i in param_start..len {
            let scope_kind = &self.v_symbol.source_infos[i].kind;
            if !matches!(scope_kind, SourceKind::Fn) {
                break;
            }

            param_count += 1;
            if param_number < param_count {
                panic!("Out of Param Number");
            }
            let expr_idx = self.edges[range[0]..=range[1]][1 + i];
            let param_type = &self.v_symbol.var_types[i].as_st_type();
            self.type_check(&param_type.clone(), expr_idx, depth);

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