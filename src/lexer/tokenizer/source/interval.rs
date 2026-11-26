use crate::parser::tree::node::Key;

pub const NO_S : u32 = u32::MAX;
pub const NO_E : u16 = u16::MAX;

#[derive(Debug, Clone, PartialEq)]
pub struct Interval {
    pub start : u32,
    pub length: u16
}

impl Interval {
    pub fn new(start : u32, end : u16) -> Self{
        Self {
            start, length: end 
        }
    }
    
    #[inline(always)]
    pub fn get(&self) -> (usize, usize){
        (self.start as usize, (self.start + self.length as u32) as usize)
        
    }
}
