use crate::lexer::tokenizer::source::token::Token;
use crate::lexer::tokenizer::source::token::Token::UpdateKw;
use crate::parser::center::par::Parser;
use crate::parser::tree::data::ast::{NONE, NodeIdx};
use crate::parser::tree::data::node::Key;

impl Parser {
    pub fn parse_var(&mut self) -> NodeIdx {
        self.eat();
        //var name
        if self.mismatch_tok(&Token::Ident) {
            return NONE;
        }
        let var_name_idx = self.push_leaf(Token::Ident, self.current - 1);

        //type
        let var_type_idx = if !matches!(self.peek(), Token::Eq) {
            if self.mismatch_tok(&Token::Colon) {
                return NONE;
            }
            if self.mismatch_one_of_toks([&Token::Type, &Token::Ident]) {
                return NONE;
            }
            self.push_leaf(Token::Type, self.current - 1)
        } else {
            self.push_leaf(Token::Type, NONE)
        };

        if self.mismatch_tok(&Token::Eq) {
            return NONE;
        }

        let expr_idx = self.parse_expression();

        if self.mismatch_tok(&Token::Scolon) {
            return NONE;
        }

        let edge_start = self.ast.edge_start();
        self.ast.edges.push(var_name_idx);
        self.ast.edges.push(var_type_idx);
        self.ast.edges.push(expr_idx);
        let edge_end = self.ast.edge_end();

        self.push_node(Token::VarKw, NONE, edge_start, edge_end)
    }

    pub fn ident_branch(&mut self) -> NodeIdx {
        match self.peek_next() {
            Token::Lparen => self.parse_func_call(),
            Token::Eq
            | Token::AddEq
            | Token::SubEq
            | Token::MulEq
            | Token::DivEq
            | Token::ModEq => self.parse_var_update(),
            _ => {
                if self.peek_next() != &Token::Scolon {
                    self.error_unexpected_token(&Token::Scolon, (self.current + 1) as usize);
                    self.eat();
                    return NONE;
                }

                self.eat();
                NONE
            }
        }
    }

    fn parse_var_update(&mut self) -> NodeIdx {
        if self.mismatch_tok(&Token::Ident) {
            return NONE;
        }
        let ident_name_idx = self.push_leaf(Token::Ident, self.current - 1);

        let op_tok = self.eat();
        let op_idx = self.push_leaf(op_tok, (self.current - 1) as Key);

        let expr_idx = self.parse_expression();

        if self.mismatch_tok(&Token::Scolon) {
            return NONE;
        }

        let start = self.ast.edge_start();
        self.ast.edges.push(ident_name_idx);
        self.ast.edges.push(op_idx);
        self.ast.edges.push(expr_idx);
        let end = self.ast.edge_end();

        self.push_node(UpdateKw, NONE, start, end)
    }
}
