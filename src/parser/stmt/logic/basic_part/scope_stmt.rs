use crate::lexer::tokenizer::source::token::Token;
use crate::parser::center::par::Parser;
use crate::parser::tree::data::ast::{NONE, NodeIdx};

impl Parser {
    pub fn parse_scope(&mut self) -> NodeIdx {
        let scope_new_start = self.stmt.scope_recorder.len();
        if self.mismatch_tok(&Token::Lbrace) && !is_stmt(self.peek()) {
            self.eat();
        }

        while !matches!(self.peek(), Token::Rbrace) {
            if matches!(self.peek(), Token::Fn | Token::EOF) {
                break;
            }

            let stmt_idx = self.matches_stmts();
            self.stmt.scope_recorder.push(stmt_idx);

            if stmt_idx == NONE {
                while !matches!(self.peek(), Token::EOF | Token::Fn) && !is_stmt(self.peek()) {
                    if matches!(self.peek(), Token::Lbrace) {
                        self.stmt.lbrace_stack.push(self.current)
                    }
                    if !self.stmt.lbrace_stack.is_empty() && matches!(self.peek(), Token::Rbrace) {
                        self.stmt.lbrace_stack.pop();
                    }

                    self.eat();
                }
            }
        }
        if self.stmt.scope_recorder[scope_new_start..].len() == 0 && self.peek() == &Token::Rbrace {
            self.stmt.scope_recorder.push(NONE);
        }

        let edge_start = self.ast.edge_start();
        self.ast
            .edges
            .extend(self.stmt.scope_recorder.drain(scope_new_start..));
        let edge_end = self.ast.edge_end();
        let idx = self.push_node(Token::Scope, NONE, edge_start, edge_end);
        if self.unclosed_delimiter() {
            return idx;
        }
        idx
    }

    fn matches_stmts(&mut self) -> NodeIdx {
        match self.peek() {
            Token::Var => self.parse_var(),
            Token::If => self.parse_if(),
            Token::For => self.parse_for(),
            Token::While => self.parse_while(),
            Token::Ident => self.ident_branch(),
            Token::Ret => self.parse_ret(),
            Token::Brk => self.parse_break(),
            Token::Ctn => self.parse_ctn(),
            Token::Print => self.parse_print(),
            Token::Lbrace => self.parse_scope(),
            Token::Fn => self.parse_function(),
            Token::Rbrace => NONE,
            Token::EOF => NONE,
            _ => panic!(
                "[Line {:?}] Find not exist statement {:?}",
                self.current_line(),
                self.peek()
            ),
        }
    }
}
pub fn is_stmt(peek: &Token) -> bool {
    matches!(
        peek,
        Token::Var
            | Token::If
            | Token::For
            | Token::While
            | Token::Ident
            | Token::Elif
            | Token::Else
            | Token::Ret
            | Token::Brk
            | Token::Ctn
    )
}
