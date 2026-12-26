use crate::lexer::tokenizer::source::token::Token;
use crate::parser::center::par::Parser;
use crate::parser::tree::data::ast::{NONE, NodeIdx};
use crate::parser::tree::data::node::Key;

impl Parser {
    pub fn parse_expression(&mut self) -> NodeIdx {
        self.stmt.comparison_op_counter = 0;
        self.expr(0.0)
    }
    fn expr(&mut self, min_bp: f32) -> NodeIdx {
        let mut lhs_idx = match self.peek() {
            Token::Int => {
                let key = self.current as Key;
                self.eat();
                self.push_leaf(Token::Int, key)
            }
            Token::Float => {
                let key = self.current as Key;
                self.eat();
                self.push_leaf(Token::Float, key)
            }
            Token::True => {
                let key = self.current as Key;
                self.eat();
                self.push_leaf(Token::True, key)
            }
            Token::False => {
                let key = self.current as Key;
                self.eat();
                self.push_leaf(Token::False, key)
            }
            Token::Sub => {
                let key = self.current as Key;
                self.eat();
                let expr_idx = self.expr(1000.0);
                let start = self.ast.edge_start();
                self.ast.edges.push(NONE);
                self.ast.edges.push(expr_idx);
                let end = self.ast.edge_end();
                self.push_node(Token::Sub, key, start, end)
            }
            Token::Lparen => {
                self.eat();
                let expr_idx = self.expr(0.0);
                if self.mismatch_tok(&Token::Rparen) {
                    return NONE;
                }
                self.stmt.comparison_op_counter = 0;
                expr_idx
            }
            Token::LogicNot => {
                let key = self.current as Key;
                self.eat();
                if self.mismatch_tok(&Token::Lparen) {
                    return NONE;
                }
                let expr_idx = self.expr(0.0);
                if self.mismatch_tok(&Token::Rparen) {
                    return NONE;
                }
                self.stmt.comparison_op_counter = 0;
                let start = self.ast.edge_start();
                self.ast.edges.push(NONE);
                self.ast.edges.push(expr_idx);
                let end = self.ast.edge_end();
                self.push_node(Token::LogicNot, key, start, end)
            }
            Token::Ident => {
                if is_func_call(&self.peek_next()) {
                    self.expr_func_call()
                } else if is_struct_call(&self.peek_next()) {
                    self.parse_struct_call()
                } else {
                    let ident_key = self.current as Key;
                    self.eat();
                    self.push_leaf(Token::Ident, ident_key)
                }
            }
            _ => {
                self.error_unexpected_expression(self.current as usize);
                self.eat();
                return NONE;
            }
        };

        loop {
            let op_tok = match self.peek() {
                non_expr_tok if !is_op(&non_expr_tok) => break,
                _ => self.peek(),
            };

            let (l_bp, r_bp) = self.infix_binding_power(&op_tok);

            if l_bp < min_bp {
                break;
            }

            let op_key = self.current as Key;
            let op_tok = self.eat();

            if is_binary_op(&op_tok) {
                self.stmt.comparison_op_counter = 0;
            }
            if is_comparison_op(&op_tok) {
                self.stmt.comparison_op_counter += 1;
            }
            if self.stmt.comparison_op_counter > 1 {
                todo!();
                //return self.error_comparison_op_chained(op_key)
            }
            let rhs_idx = self.expr(r_bp);

            let start = self.ast.edge_start();
            self.ast.edges.push(lhs_idx);
            self.ast.edges.push(rhs_idx);
            let end = self.ast.edge_end();

            lhs_idx = self.push_node(op_tok, op_key, start, end)
        }
        lhs_idx
    }

    fn infix_binding_power(&self, op: &Token) -> (f32, f32) {
        match op {
            Token::LogicAnd | Token::LogicOr => (0.1, 0.2),
            Token::EqEq | Token::NotEq => (0.3, 0.3),
            Token::Grt | Token::Les => (0.5, 0.6),
            Token::GrtEq | Token::LesEq => (0.7, 0.8),
            Token::Add | Token::Sub => (1.0, 2.0),
            Token::Div | Token::Mod => (3.0, 3.1),
            Token::Mul => (4.0, 4.0),
            Token::Dot => (67.1, 67.2),
            _ => panic!(
                "[Line {:?}]Unknown Operator : {:?}",
                self.current_line(),
                op
            ),
        }
    }
}

fn is_func_call(peek: &Token) -> bool {
    matches!(peek, &Token::Lparen)
}

fn is_struct_call(peek: &Token) -> bool {
    matches!(peek, &Token::Lbrace)
}

pub fn is_expr_val(peek: &Token) -> bool {
    peek == &Token::Int
        || peek == &Token::Float
        || peek == &Token::Ident
        || peek == &Token::True
        || peek == &Token::Sub
        || peek == &Token::Lparen
        || peek == &Token::LogicNot
}

pub fn is_op(tok: &Token) -> bool {
    is_regular_op(tok) || is_comparison_op(tok) || is_binary_op(tok) || tok == &Token::Dot
}

fn is_regular_op(tok: &Token) -> bool {
    match tok {
        Token::Add | Token::Sub | Token::Mul | Token::Div | Token::Mod => true,
        _ => false,
    }
}

fn is_comparison_op(tok: &Token) -> bool {
    match tok {
        Token::Les | Token::LesEq | Token::Grt | Token::GrtEq | Token::NotEq | Token::EqEq => true,
        _ => false,
    }
}

fn is_binary_op(tok: &Token) -> bool {
    match tok {
        Token::LogicAnd | Token::LogicOr => true,
        _ => false,
    }
}
