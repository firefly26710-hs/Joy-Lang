use crate::lexer::tokenizer::source::token::Token;
use crate::parser::tree::data::ast::NONE;
use crate::parser::center::par::Parser;
use crate::parser::stmt::logic::scope_stmt::is_stmt;

impl Parser{
    pub fn build_tree(&mut self){
        while self.peek() != &Token::EOF{
            if matches!(self.peek(),  Token::EOF){
                break;
            }

            let func_idx = self.parse_function();
            self.stmt.programs.push(func_idx);

            if func_idx == NONE{
                while !matches!(self.peek(), Token::EOF | Token::Fn) && !is_stmt(self.peek()) {
                    self.eat();
                }
            }
        }


        let start = self.ast.edge_start();
        if self.stmt.programs.len() == 0{
            self.ast.edges.push(NONE);
        }
        self.ast.edges.extend(self.stmt.programs.drain(..));
        let end = self.ast.edge_end();

        self.push_node(Token::Program, NONE, start, end);


    }
}