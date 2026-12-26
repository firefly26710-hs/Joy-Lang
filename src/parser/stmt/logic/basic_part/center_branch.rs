use crate::lexer::tokenizer::source::token::Token;
use crate::parser::center::par::Parser;
use crate::parser::tree::data::ast::NodeIdx;

impl Parser {
    pub fn center_branch(&mut self) -> NodeIdx {
        match self.peek() {
            Token::Fn => self.parse_function(),
            Token::Struct => self.parse_struct(),
            _ => todo!(),
        }
    }
}
