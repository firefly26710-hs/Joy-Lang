use crate::lexer::tokenizer::source::token::Token;
use crate::parser::center::par::Parser;
use crate::parser::tree::data::ast::{NONE, NodeIdx};

impl Parser {
    pub fn parse_for(&mut self) -> NodeIdx {
        self.eat();
        if self.mismatch_tok(&Token::Ident) {
            return NONE;
        }
        let loop_ident_idx = self.push_leaf(Token::Ident, self.current - 1);
        if self.mismatch_tok(&Token::In) {
            return NONE;
        }

        let start_number_idx = self.parse_expression();

        if self.mismatch_tok(&Token::Range) {
            return NONE;
        }

        let end_number_idx = self.parse_expression();

        if self.mismatch_tok(&Token::Vertical) {
            return NONE;
        }

        let step_number_idx = self.parse_expression();

        let block_idx = self.parse_scope();

        let start = self.ast.edge_start();
        self.ast.edges.push(loop_ident_idx);
        self.ast.edges.push(start_number_idx);
        self.ast.edges.push(end_number_idx);
        self.ast.edges.push(step_number_idx);
        self.ast.edges.push(block_idx);
        let end = self.ast.edge_end();
        self.push_node(Token::ForKw, NONE, start, end)
    }

    pub fn parse_while(&mut self) -> NodeIdx {
        self.eat();
        let expr_idx = self.parse_expression();

        let stmts_idx = self.parse_scope();

        let start = self.ast.edge_start();
        self.ast.edges.push(expr_idx);
        self.ast.edges.push(stmts_idx);
        let end = self.ast.edge_end();
        self.push_node(Token::WhileKw, NONE, start, end)
    }

    pub fn parse_break(&mut self) -> NodeIdx {
        let brk_key = self.current as u32;
        self.eat();

        if self.mismatch_tok(&Token::Scolon) {
            return NONE;
        }

        self.push_leaf(Token::BrkKw, brk_key)
    }

    pub fn parse_ctn(&mut self) -> NodeIdx {
        let ctn_key = self.current as u32;
        self.eat();

        if self.mismatch_tok(&Token::Scolon) {
            return NONE;
        }

        self.push_leaf(Token::CtnKw, ctn_key)
    }
}
