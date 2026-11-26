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
                Token::VarKw   => self.analyze_var(node_idx, depth),
                Token::IfKw    => todo!(),
                Token::ForKw   => todo!(),
                Token::WhileKw => todo!(),
                Token::BrkKw   => todo!(),
                Token::CtnKw   => todo!(),
                Token::UpdateKw=> self.analyze_update(node_idx, depth),
                Token::PrintKw => self.analyze_print(node_idx, depth),
                Token::CallKw  => self.analyze_call(node_idx, depth),
                Token::RetKw   => self.analyze_ret(node_idx, depth),
                _ => unreachable!()
            }
        }
    }
}