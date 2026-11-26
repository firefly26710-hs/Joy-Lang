use crate::lexer::tokenizer::source::interval::{Interval, NO_E, NO_S};
use crate::lexer::tokenizer::source::token::Token;
use crate::parser::diagnostic::source::issue::ParserIssue;
use crate::parser::tree::ast::{NodeIdx, NONE};
use crate::parser::tree::node::{Key, Node};
use crate::parser::center::par::Parser;

impl Parser{
    pub fn push_node(
        &mut self,
        tok : Token,
        key : Key,
        start: u32,
        end: u16
    ) -> NodeIdx{
        self.ast.nodes.push(
            Node::new(tok, key, Interval::new(start, end))
        );

        (self.ast.nodes.len() - 1) as NodeIdx
    }

    pub fn push_leaf(
        &mut self,
        tok : Token,
        key : Key
    ) ->NodeIdx{
        self.push_node(tok, key, NO_S, NO_E)
    }

    pub fn print_node(&mut self){
        for (i, node) in self.ast.nodes.iter().enumerate() {
            println!("Number : {i}");
            println!("Node : {:?}", node);

            let idxs = &node.edge_span;
            let l_idx = idxs.start;
            let r_idx = idxs.length;

            if l_idx != NO_S && r_idx != NO_E {
                println!("Edge : {:?}", &self.ast.edges[l_idx as usize..=(l_idx + r_idx as u32) as usize]);
            }

            let key = node.key;
            if key == NONE{continue}
            let interval = &self.intervals[key as usize];
            let start = interval.start as usize;
            let end   = interval.length as usize;
            println!("String : {:?}\n", &self.input[start..start+end]);
        }
    }

}