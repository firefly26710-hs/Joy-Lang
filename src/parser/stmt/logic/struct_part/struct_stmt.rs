use crate::lexer::tokenizer::source::token::Token;
use crate::parser::center::par::Parser;
use crate::parser::tree::data::ast::{NONE, NodeIdx};

impl Parser {
    pub fn parse_struct(&mut self) -> NodeIdx {
        self.eat();
        if self.unexpected(&Token::Ident) {
            return NONE;
        }
        let struct_name_idx = self.push_leaf(Token::Ident, self.current - 1);
        self.stmt.special_recorder.push(struct_name_idx);
        if self.unexpected(&Token::Lbrace) && self.peek_next() != &Token::Ident {
            self.eat();
        }

        while !matches!(self.peek(), Token::Fn | Token::Rbrace) {
            if matches!(self.peek(), Token::EOF) {
                break;
            }

            if self.unexpected(&Token::Ident) {
                return NONE;
            }
            let ident_idx = self.push_leaf(Token::Ident, self.current - 1);
            if self.unexpected(&Token::Colon) {
                return NONE;
            }
            if self.mismatch_one_of_toks([&Token::Type, &Token::Ident]) {
                return NONE;
            }
            let type_idx = self.push_leaf(Token::Type, self.current - 1);
            if self.unexpected(&Token::Comma) {
                return NONE;
            }
            self.stmt.special_recorder.push(ident_idx);
            self.stmt.special_recorder.push(type_idx);
        }


        if self.unclosed_delimiter() {
            return NONE;
        }
        let edge_start = self.ast.edge_start();
        self.ast.edges.extend(self.stmt.special_recorder.drain(..));
        let edge_end = self.ast.edge_end();

        self.push_node(Token::StructKw, NONE, edge_start, edge_end)
    }

    pub fn parse_struct_call(&mut self) -> NodeIdx {
        let d_start = self.stmt.struct_call_recorder.len();
        self.eat();
        let struct_name_idx = self.push_leaf(Token::Ident, self.current - 1);
        self.stmt.struct_call_recorder.push(struct_name_idx);
        if self.unexpected(&Token::Lbrace) {
            return NONE;
        };
        while !matches!(self.peek(), Token::Rbrace) {
            if self.unexpected(&Token::Ident) {
                return NONE;
            }
            let field_name_idx = self.push_leaf(Token::Ident, self.current - 1);
            if self.unexpected(&Token::Colon) {
                return NONE;
            }

            let expr_idx = self.parse_expression();
            self.stmt.struct_call_recorder.push(field_name_idx);
            self.stmt.struct_call_recorder.push(expr_idx);
            match self.peek() {
                Token::Comma => self.eat(),
                Token::Rbrace => break,
                _ => break,
            };
        }

        if self.unclosed_delimiter() {
            return NONE;
        }

        let start = self.ast.edge_start();
        self.ast
            .edges
            .extend(self.stmt.struct_call_recorder.drain(d_start..));
        let end = self.ast.edge_end();

        self.push_node(Token::StructCallKw, NONE, start, end)
    }
}
