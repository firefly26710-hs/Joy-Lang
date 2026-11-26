use std::os::unix::raw::uid_t;
use crate::lexer::tokenizer::source::token::Token;
use crate::parser::tree::data::ast::NodeIdx;
use crate::semantic::center::sema::Semantic;

impl Semantic{
    pub fn analyze_scope(&mut self, scope_idx : NodeIdx, depth : u8){
        let (start, end) = self.nodes[scope_idx as usize].usize_get();
        let len = self.edges[start..=end].len();

        for i in 0..len{
            let node_idx = self.edges[start..=end][i] as usize;
            let kw_tok = &self.nodes[node_idx].token;
            match kw_tok{
                Token::VarKw   => todo!(),
                Token::IfKw    => todo!(),
                Token::ForKw   => todo!(),
                Token::WhileKw => todo!(),
                Token::BrkKw   => todo!(),
                Token::CtnKw   => todo!(),
                Token::UpdateKw=> todo!(),
                Token::PrintKw => todo!(),
                Token::CallKw  => todo!(),
                Token::RetKw   => todo!(),
                _ => unreachable!()
            }
        }
    }
}