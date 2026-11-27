use crate::lexer::tokenizer::source::token::Token;
use crate::parser::center::par::Parser;
use crate::parser::tree::data::ast::{NONE, NodeIdx};
use crate::parser::tree::data::node::{Key, Node};

impl Parser {
    pub fn push_node(
        &mut self,
        tok  : Token,
        key  : Key,
        start: u32,
        end  : u32
    ) -> NodeIdx{
        dbg!(&tok);
        self.ast.nodes.push(
            Node::new(tok, key, start, (end - start) as u16)
        );

        (self.ast.nodes.len() - 1) as NodeIdx
    }

    pub fn push_leaf(
        &mut self,
        tok : Token,
        key : Key
    ) ->NodeIdx{
        self.push_node(tok, key, NONE, NONE)
    }

    pub fn print_node(&mut self){
        for (i, node) in self.ast.nodes.iter().enumerate() {
            println!("Number : {i}");
            println!("Node : {:?}", node);

            let (l_idx, r_idx) = node.u32_get();
            if l_idx != NONE && r_idx != NONE{
                println!("Edge : {:?}", &self.ast.edges[l_idx as usize..=r_idx as usize]);
            }

            let key = node.key;
            if key == NONE{continue}
            let interval = &self.intervals[key as usize];
            let start = interval.start as usize;
            let end   = interval.end as usize;
            println!("String : {:?}\n", &self.input[start..end]);
        }
    }

}