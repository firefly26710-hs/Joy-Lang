use crate::lexer::tokenizer::source::interval::Interval;
use crate::lexer::tokenizer::source::token::Token;
use crate::parser::tree::data::ast::NONE;

pub type Key = u32;

#[derive(Debug)]
pub struct Node{
    pub token    : Token,
    pub key      : Key,
    pub start    : u32,
    pub len      : u16
}

impl Node {
    pub fn new(token: Token, key : Key, start : u32, len : u16) -> Self{
        Self{
            token,
            key,
            start,
            len
        }
    }

    pub fn usize_get(&self) -> (usize, usize){
        (self.start as usize, (self.start + self.len as u32) as usize)
    }

    pub fn u32_get(&self) -> (u32, u32){
        if self.start == NONE{
            return (NONE, NONE)
        }
        (self.start, self.start + self.len as u32)
    }


}
