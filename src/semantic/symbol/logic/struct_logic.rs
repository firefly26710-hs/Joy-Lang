use crate::lexer::tokenizer::source::interval::Interval;
use crate::lexer::tokenizer::source::token::Token;
use crate::parser::tree::data::ast::{NodeIdx, NONE};
use crate::parser::tree::data::node::Key;
use crate::semantic::center::sema::Semantic;
use crate::semantic::symbol::data::kind_src::source_kind::SourceKind;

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
        let b_start = self.s_symbol.p_names.len();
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
        let b_end = self.s_symbol.p_names.len();
        let name_idx = self.edges[start..=end][0];
        let name_key = self.nodes[name_idx as usize].key;


        if b_start == b_end{
            self.insert_range(name_key, Interval::new(NONE, NONE));
        }else{
            self.insert_range(name_key, Interval::new(b_start as u32, (b_end - 1) as u32));
        }
    }

    pub fn insert_struct_symbol(&mut self, p_name_key : Key, p_type_key : Key){
        self.s_symbol.p_names.push(p_name_key);
        let p_type = self.type_mapping(p_type_key);
        self.s_symbol.p_types.push(p_type);
    }

    pub fn insert_range(&mut self, name_key : Key, range : Interval){
        self.s_symbol.name_keys.push(name_key);
        self.s_symbol.range.push(range);
    }


}