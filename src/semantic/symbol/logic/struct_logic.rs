use crate::lexer::tokenizer::source::interval::Interval;
use crate::lexer::tokenizer::source::token::Token;
use crate::parser::tree::data::ast::{NodeIdx, NONE};
use crate::parser::tree::data::node::Key;
use crate::semantic::center::sema::Semantic;
use crate::semantic::symbol::data::kind_src::source_kind::SourceKind;
use crate::semantic::type_check::data::type_state::TypeState;

impl Semantic{

    pub fn get_range(&self, struct_name_key : Key) -> &Interval{
        for (i, key) in self.s_symbol.name_keys.iter().enumerate(){
            if self.matches_str(struct_name_key, *key){
                return &self.s_symbol.range[i];
            }
        }
        unreachable!()
    }
    pub fn assign_struct(&mut self, idx : NodeIdx){
        let (start, end) = self.nodes[idx as usize].usize_get();
        let struct_name_idx = self.edges[start..=end][0] as usize;
        let struct_name_key = self.nodes[struct_name_idx].key;
        self.stc_collect(struct_name_key, SourceKind::Struct);
        
        
        let len= self.edges[start..=end].len() - 1;
        let b_start = self.s_symbol.m_names.len();
        for i in 0..len{
            let edges = &self.edges[start..=end];
            let tok= &self.nodes[edges[1 + i] as usize].token;
                match tok{
                    Token::Ident =>{
                        let ident_idx = edges[1 + i] as usize;
                        let type_idx = edges[(1 + i) + 1] as usize;
                        let p_name_key = self.nodes[ident_idx].key;
                        let p_type_key = self.nodes[type_idx].key;
                        self.insert_struct_symbol(p_name_key, p_type_key);
                    },
                    Token::FuncKw =>{
                        let func_idx = edges[1 + i];
                        self.assign_function(func_idx, SourceKind::Struct, struct_name_key, 1);
                    },
                _ => continue
            }
        }
        let b_end = self.s_symbol.m_names.len();
        let name_idx = self.edges[start..=end][0];
        let name_key = self.nodes[name_idx as usize].key;


        if b_start == b_end{
            self.insert_range(name_key, Interval::new(NONE, NONE));
        }else{
            self.insert_range(name_key, Interval::new(b_start as u32, (b_end - 1) as u32));
        }
    }

    pub fn is_struct_exist(&self, name_key : Key) -> bool{
        for key in &self.s_symbol.name_keys{
            if self.matches_str(name_key, *key){
                return true;
            }
        }
        false
    }

    pub fn check_struct_member_type(&mut self, name_key : Key, range : [usize ; 2], depth : u8){
        let name_interval = &self.intervals[name_key as usize];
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

        let (b_start, b_end) = self.s_symbol.range[idx].get();
        let member_number = self.s_symbol.m_names[b_start..=b_end].len();
        let mut expr_count = 0;

        let expr_idxs = &self.edges[range[0]..=range[1]][1..];
        let expr_number = expr_idxs.len();
        let (r_start, r_end) = self.s_symbol.range[idx].get();
        for i in 0..expr_number{
            expr_count += 1;
            if expr_count > member_number{
                todo!()
            }
            
            let expr_idx = self.edges[range[0]..=range[1]][1 + i];
            let m_type = self.s_symbol.m_types[r_start..=r_end][i];
            self.type_check(&m_type, expr_idx, depth);

        }

    }

    pub fn look_up_member_type(&self, name_key : Key, member_key : Key) -> TypeState{
        for (i, key) in self.s_symbol.name_keys.iter().enumerate(){
            if self.matches_str(name_key, *key){
                let (start, end) = self.s_symbol.range[i].get();
                let part_m_name = &self.s_symbol.m_names[start..=end];
                let len = part_m_name.len();
                for j in 0..len{
                    let m_name = part_m_name[j];
                    if self.matches_str(member_key, m_name){
                        let m_type = self.s_symbol.m_types[start..=end][j];
                        return m_type.as_type_state();
                    }
                }
            }
        }

        unreachable!()
    }

    pub fn look_up_struct_fn_type(&mut self, name_key : Key, fn_call_idx: NodeIdx, depth : u8) -> TypeState{
        let (start, end) = self.nodes[fn_call_idx as usize].usize_get();
        let edges = &self.edges[start..=end];
        let fn_name_idx  = edges[0] as usize;
        let fn_name_key = self.nodes[fn_name_idx].key;

        let len = self.f_symbol.func_keys.len();

        for i in 0..len{
            let src_name_key = self.f_symbol.src_name_keys[i];
            if src_name_key == NONE{continue;}
            let cur_fn_name_key = self.f_symbol.func_keys[i];
                if self.matches_str(name_key, src_name_key)
                && self.matches_str(fn_name_key, cur_fn_name_key){
                    return self.analyze_fn_call(fn_call_idx as usize, depth);
            }
        }

        TypeState::Phi(name_key)
    }

    pub fn insert_struct_symbol(&mut self, p_name_key : Key, p_type_key : Key){
        self.s_symbol.m_names.push(p_name_key);
        let p_type = self.trans_to_st_type(p_type_key);
        self.s_symbol.m_types.push(p_type);
    }

    pub fn insert_range(&mut self, name_key : Key, range : Interval){
        self.s_symbol.name_keys.push(name_key);
        self.s_symbol.range.push(range);
    }


}