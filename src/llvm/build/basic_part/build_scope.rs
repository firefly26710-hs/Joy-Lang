use crate::lexer::tokenizer::source::token::Token;
use crate::llvm::codegen::Codegen;
use crate::parser::tree::data::ast::{NONE, NodeIdx};

impl<'ctx> Codegen<'ctx> {
    pub fn build_scope(&mut self, stmts_idx: NodeIdx, depth: u8) {
        self.scope_id += 1;
        if stmts_idx == NONE {
            return;
        }
        let (a_start, a_end) = self.semantic.nodes[stmts_idx as usize].usize_get();
        let len = self.semantic.edges[a_start..=a_end].len();

        for i in 0..len {
            let kw_idx = self.semantic.edges[a_start..=a_end][i];
            if kw_idx == NONE {
                continue;
            }
            let tok = &self.semantic.nodes[kw_idx as usize].token;
            let (b_start, b_end) = self.semantic.nodes[kw_idx as usize].usize_get();
            match tok {
                Token::VarKw => self.build_var_stmt(b_start, b_end, depth),
                Token::UpdateKw => self.build_update_data(b_start, b_end, depth),
                Token::IfKw => self.build_if_stmt(b_start, b_end, depth),
                Token::RetKw => self.build_ret_stmt(b_start, b_end, depth),
                Token::FnCallKw => self.build_call_stmt(b_start, b_end, depth),
                Token::ForKw => self.build_for_stmt(b_start, b_end, depth),
                Token::WhileKw => self.build_while_stmt(b_start, b_end, depth),
                Token::PrintKw => self.build_print_stmt(b_start, b_end, depth),
                Token::BrkKw => self.build_brk_stmt(),
                Token::CtnKw => self.build_ctn_stmt(),
                Token::Scope => self.build_scope(kw_idx, depth + 1),
                _ => panic!("Unknown Stmt : {:?}", tok),
            }
        }
    }
}
