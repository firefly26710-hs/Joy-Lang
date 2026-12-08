use crate::lexer::tokenizer::source::token::Token;
use crate::semantic::center::sema::Semantic;

impl Semantic {
    // pub fn analyze_struct(&mut self, struct_idx: usize) {
    //     let (a_start, a_end) = self.nodes[struct_idx].usize_get();
    //     let len = self.edges[a_start..=a_end].len();
    // 
    //     for i in 0..len{
    //         let edges = &self.edges[a_start..=a_end];
    //         if self.nodes[edges[i] as usize].token == Token::FuncKw{
    //             let idx = edges[i] as usize;
    //             self.analyze_function(idx);
    //         }
    //     }
    // }
}