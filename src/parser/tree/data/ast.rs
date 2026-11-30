use crate::parser::tree::data::node::Node;
pub const NONE : u32 = u32::MAX;
pub const MAX_SIZE : usize = 1024;


pub type NodeIdx = u32;
pub struct AST{
    pub nodes : Vec<Node>,
    pub edges: Vec<NodeIdx>,

   
}

impl AST{
    pub fn init() -> Self{
        Self{
            nodes : Vec::with_capacity(MAX_SIZE),
            edges : Vec::with_capacity(MAX_SIZE),

            
        }
    }
    
    pub fn edge_push(&mut self, idx : NodeIdx){
        self.edges.push(idx);
    }
    
    pub fn edge_start(&self) -> u32{
        self.edges.len() as u32
    }
    
    pub fn edge_end(&self) -> u32{
        if self.edges.len() == 0{
            panic!("zero length ");
        }
        (self.edges.len() - 1) as u32
    }



}
