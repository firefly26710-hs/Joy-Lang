use crate::lexer::tokenizer::source::token::Token;
use crate::parser::center::par::Parser;
use crate::parser::tree::data::ast::NONE;

impl Parser {
    pub fn build_tree(&mut self) {
        while self.peek() != &Token::EOF {
            let unit_idx = self.center_branch();
            self.stmt.programs.push(unit_idx);

            if unit_idx == NONE {
                while !matches!(self.peek(), Token::EOF | Token::Fn) {
                    self.eat();
                }
            }
        }

        let start = self.ast.edge_start();
        if self.stmt.programs.len() == 0 {
            self.ast.edges.push(NONE);
        }
        self.ast.edges.extend(self.stmt.programs.drain(..));
        let end = self.ast.edge_end();

        self.push_node(Token::Program, NONE, start, end);
    }
}
