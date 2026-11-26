use crate::lexer::tokenizer::source::interval::Interval;
use crate::lexer::tokenizer::source::token::Token;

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

    pub fn u32_get(&self) -> (u32, u32){
        (self.start, self.start + self.len as u32)
    }

    pub fn usize_get(&self) -> (usize, usize){
        (self.start as usize, (self.start + self.len as u32) as usize)
    }
}
