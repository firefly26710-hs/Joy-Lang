use crate::lexer::tokenizer::source::token::Token;
use crate::parser::tree::data::ast::{NONE, NodeIdx};
use crate::semantic::center::sema::Semantic;

impl Semantic {
    pub fn analyze_scope(&mut self, scope_idx: NodeIdx, depth: u8) {
        self.scope_id += 1;
        let (start, end) = self.nodes[scope_idx as usize].usize_get();
        let len = self.edges[start..=end].len();
        for i in 0..len {
            let node_idx = self.edges[start..=end][i] as usize;
            if node_idx as u32 == NONE {
                continue;
            };
            let kw_tok = &self.nodes[node_idx].token;
            match kw_tok {
                Token::VarKw => self.analyze_var(node_idx, depth),
                Token::IfKw => self.analyze_if(node_idx, depth),
                Token::ForKw => self.analyze_for(node_idx, depth),
                Token::WhileKw => self.analyze_while(node_idx, depth),
                Token::BrkKw => self.analyze_ctn_or_brk(node_idx),
                Token::CtnKw => self.analyze_ctn_or_brk(node_idx),
                Token::UpdateKw => self.analyze_update(node_idx, depth),
                Token::PrintKw => self.analyze_print(node_idx, depth),
                Token::FnCallKw => {
                    self.analyze_fn_call(node_idx, depth);
                    continue;
                }
                Token::RetKw => self.analyze_ret(node_idx, depth),
                _ => unreachable!(),
            }
        }
    }
}
