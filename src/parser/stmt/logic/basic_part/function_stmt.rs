use crate::lexer::tokenizer::source::token::Token;
use crate::parser::tree::data::ast::NONE;
use crate::parser::tree::data::ast::NodeIdx;
use crate::parser::tree::data::node::Key;

use crate::parser::center::par::Parser;
use crate::parser::stmt::logic::basic_part::expr::is_expr_val;

impl Parser {
    pub fn parse_function(&mut self) -> NodeIdx {
        if self.mismatch_tok(&Token::Fn) {
            return NONE;
        }
        if self.mismatch_tok(&Token::Ident) {
            return NONE;
        }
        let func_name_node_idx = self.push_leaf(Token::Ident, self.current - 1);
        self.stmt.func_recorder.push(func_name_node_idx);

        if self.mismatch_tok(&Token::Lparen) {
            return NONE;
        }

        let has_declared_arg = self.peek() == &Token::Ident;

        if has_declared_arg {
            loop {
                if self.mismatch_tok(&Token::Ident) {
                    return NONE;
                }
                let arg_idx = self.push_leaf(Token::Ident, self.current - 1);

                if self.mismatch_tok(&Token::Colon) {
                    return NONE;
                }
                if self.mismatch_one_of_toks([&Token::Type, &Token::Ident]) {
                    return NONE;
                }

                let type_idx = self.push_leaf(Token::Type, self.current - 1);

                self.stmt.func_recorder.push(arg_idx);
                self.stmt.func_recorder.push(type_idx);

                match self.peek() {
                    Token::Rparen => break,
                    Token::Comma => self.eat(),
                    _ => break,
                };
            }
        }

        if self.mismatch_tok(&Token::Rparen) {
            return NONE;
        }
        if self.mismatch_tok(&Token::Eq) {
            return NONE;
        }

        if self.mismatch_one_of_toks([&Token::Type, &Token::Ident]) {
            return NONE;
        }
        let ret_type_idx = self.push_leaf(Token::Type, self.current - 1);
        self.stmt.func_recorder.push(ret_type_idx);

        let stmt_idx = self.parse_scope();
        self.stmt.func_recorder.push(stmt_idx);
        let start = self.ast.edge_start();
        self.ast.edges.extend(self.stmt.func_recorder.drain(..));
        let end = self.ast.edge_end();

        self.push_node(Token::FuncKw, NONE, start, end)
    }

    pub fn parse_ret(&mut self) -> NodeIdx {
        let ret_tok_idx = self.push_leaf(Token::Ret, self.current);
        self.eat();
        let expr_idx: Option<NodeIdx> = if is_expr_val(&self.peek()) {
            Some(self.parse_expression())
        } else {
            None
        };
        if self.mismatch_tok(&Token::Scolon) {
            return NONE;
        }

        let start = self.ast.edge_start();
        self.ast.edge_push(ret_tok_idx);

        if expr_idx != None {
            self.ast.edges.push(expr_idx.unwrap())
        } else {
            self.ast.edges.push(NONE);
        }
        let end = self.ast.edge_end();

        self.push_node(Token::RetKw, NONE, start, end)
    }

    pub fn parse_func_call(&mut self) -> NodeIdx {
        let expr_func_idx = self.expr_func_call();
        if self.mismatch_tok(&Token::Scolon) {
            return NONE;
        }
        expr_func_idx
    }

    pub fn expr_func_call(&mut self) -> NodeIdx {
        let d_start = self.stmt.func_call_recorder.len();

        let func_name_key = self.current as Key;

        let func_name_idx = {
            self.eat();
            self.push_leaf(Token::Ident, func_name_key)
        };

        self.stmt.func_call_recorder.push(func_name_idx);
        if self.mismatch_tok(&Token::Lparen) {
            return NONE;
        }

        let has_param = self.peek() != &Token::Rparen;

        if has_param {
            loop {
                let expr_idx = self.parse_expression();
                self.stmt.func_call_recorder.push(expr_idx);
                match self.peek() {
                    Token::Comma => self.eat(),
                    Token::Rparen => break,
                    _ => break,
                };
            }
        }
        if self.mismatch_tok(&Token::Rparen) {
            return NONE;
        }

        let start = self.ast.edge_start();
        self.ast
            .edges
            .extend(self.stmt.func_call_recorder.drain(d_start..));
        let end = self.ast.edge_end();

        self.push_node(Token::FnCallKw, NONE, start, end)
    }

    pub fn parse_print(&mut self) -> NodeIdx {
        self.eat();

        if self.mismatch_tok(&Token::Lparen) {
            return NONE;
        }

        if self.mismatch_tok(&Token::Type) {
            return NONE;
        }
        let type_idx = self.push_leaf(Token::Type, self.current - 1);

        if self.mismatch_tok(&Token::Comma) {
            return NONE;
        }
        let expr_idx = self.parse_expression();

        if self.mismatch_tok(&Token::Rparen) {
            return NONE;
        }
        if self.mismatch_tok(&Token::Scolon) {
            return NONE;
        }

        let edges_start = self.ast.edge_start();
        self.ast.edges.push(type_idx);
        self.ast.edges.push(expr_idx);
        let edges_end = self.ast.edge_end();

        self.push_node(Token::PrintKw, NONE, edges_start, edges_end)
    }
}
