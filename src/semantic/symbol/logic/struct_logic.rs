use crate::lexer::tokenizer::source::interval::Interval;
use crate::lexer::tokenizer::source::token::Token;
use crate::parser::tree::data::ast::{NONE, NodeIdx};
use crate::parser::tree::data::node::Key;
use crate::semantic::center::sema::Semantic;
use crate::semantic::type_check::data::type_state::TypeState;

impl Semantic {
    pub fn get_range(&self, struct_name_key: Key) -> &Interval {
        for (i, key) in self.s_symbol.name_keys.iter().enumerate() {
            if self.matches_str(struct_name_key, *key) {
                return &self.s_symbol.range[i];
            }
        }
        unreachable!()
    }
    pub fn assign_struct(&mut self, idx: NodeIdx) {
        let (start, end) = self.nodes[idx as usize].usize_get();

        let len = self.edges[start..=end].len() - 1;
        let b_start = self.s_symbol.m_names.len();
        for i in 0..len {
            let edges = &self.edges[start..=end];
            let tok = &self.nodes[edges[1 + i] as usize].token;
            match tok {
                Token::Ident => {
                    let ident_idx = edges[1 + i] as usize;
                    let type_idx = edges[(1 + i) + 1] as usize;
                    let p_name_key = self.nodes[ident_idx].key;
                    let p_type_key = self.nodes[type_idx].key;
                    self.insert_struct_symbol(p_name_key, p_type_key);
                }
                _ => continue,
            }
            self.s_symbol.is_used.push(false);
        }
        let b_end = self.s_symbol.m_names.len();
        let name_idx = self.edges[start..=end][0];
        let name_key = self.nodes[name_idx as usize].key;

        self.s_symbol.name_keys.push(name_key);
        if b_start == b_end {
            self.s_symbol.range.push(Interval::new(NONE, NONE))
        } else {
            self.s_symbol
                .range
                .push(Interval::new(b_start as u32, b_end as u32))
        }
    }

    pub fn is_struct_exist(&self, name_key: Key) -> bool {
        for key in &self.s_symbol.name_keys {
            if self.matches_str(name_key, *key) {
                return true;
            }
        }
        false
    }

    pub fn check_struct_member_call(
        &mut self,
        struct_name_key: Key,
        range: [usize; 2],
        depth: u8
    )
    {
        self.s_symbol.is_used.fill(false);
        let name_interval = &self.intervals[struct_name_key as usize];
        let name_start = name_interval.start as usize;
        let name_end = name_interval.end as usize;

        let len = self.s_symbol.name_keys.len();

        let mut idx = 0;
        for i in 0..len {
            let cur_name_key = self.s_symbol.name_keys[i];
            let input = &self.input[name_start..name_end];
            let (b_start, b_end) = self.intervals[cur_name_key as usize].get();
            let cur_str = &self.input[b_start..b_end];

            if input == cur_str {
                idx = i;
                break;
            }
        }

        let (f_start, f_end) = self.s_symbol.range[idx].get();
        let (r_start, r_end) = self.s_symbol.range[idx].get();
        let field_number = self.edges[range[0]..=range[1]].len() / 2;
        let actual_number = self.s_symbol.m_names[f_start..f_end].len();

        for j in 0..field_number {
            let field_name_idx = self.edges[range[0]..=range[1]][j * 2];

            let field_name_key = self.nodes[field_name_idx as usize].key;
            let mut is_field_exist = false;
            for k in 0..actual_number {
                let actual_name_key =self.s_symbol.m_names[f_start..f_end][k];
                if self.matches_str(field_name_key, actual_name_key) {
                     let is_used = self.s_symbol.is_used[f_start..f_end][k];
                     if !is_used{
                         is_field_exist = true;
                         self.s_symbol.is_used[f_start..f_end][k] = true;
                         break;
                     }else{
                         self.error_field_duplicate_specified(
                             field_name_key as usize
                         );
                         break;
                     }
                }
            }

            if !is_field_exist{
                self.error_field_not_found(
                    struct_name_key as usize, field_name_key as usize
                )
            }

             if is_field_exist {
                 let field_type_idx = self.s_symbol.m_types[r_start..r_end][j];
                 let field_expr_idx = self.edges[range[0]..=range[1]][1 + j * 2];
                 self.type_check(&field_type_idx, field_expr_idx, depth);
             }

        }

        if self.s_symbol.is_used[f_start..f_end].contains(&false) {
            for i in 0..actual_number{
                let is_used = self.s_symbol.is_used[f_start..f_end][i];
                if !is_used{
                    let field_name_key = self.s_symbol.m_names[f_start..f_end][i];
                    self.error_missing_field(
                        struct_name_key as usize, field_name_key as usize
                    );
                }
            }
        }

    }

    pub fn look_up_member_type(&mut self, name_key: Key, member_key: Key) -> TypeState {
        for (i, key) in self.s_symbol.name_keys.iter().enumerate() {
            if self.matches_str(name_key, *key) {
                let (start, end) = self.s_symbol.range[i].get();
                let m_names = &self.s_symbol.m_names[start..end];
                let len = m_names.len();
                for j in 0..len {
                    let m_name = m_names[j];
                    if self.matches_str(member_key, m_name) {
                        let m_type = self.s_symbol.m_types[start..end][j];
                        return m_type.as_type_state();
                    }
                }
            }
        }

        self.error_field_not_found(name_key as usize, member_key as usize);
        TypeState::Phi(member_key)
    }

    pub fn look_up_struct_fn_type(
        &mut self,
        name_key: Key,
        fn_call_idx: NodeIdx,
        depth: u8,
    ) -> TypeState {
        let (start, end) = self.nodes[fn_call_idx as usize].usize_get();
        let edges = &self.edges[start..=end];
        let fn_name_idx = edges[0] as usize;
        let fn_name_key = self.nodes[fn_name_idx].key;

        let len = self.f_symbol.func_keys.len();

        for i in 0..len {
            let cur_fn_name_key = self.f_symbol.func_keys[i];
            if self.matches_str(fn_name_key, cur_fn_name_key) {
                return self.analyze_fn_call(fn_call_idx as usize, depth);
            }
        }

        TypeState::Phi(name_key)
    }

    pub fn insert_struct_symbol(&mut self, p_name_key: Key, p_type_key: Key) {
        self.s_symbol.m_names.push(p_name_key);
        let p_type = self.trans_to_st_type(p_type_key);
        self.s_symbol.m_types.push(p_type);
    }
}
