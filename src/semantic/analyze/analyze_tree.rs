use crate::lexer::tokenizer::source::token::Token;
use crate::parser::tree::data::ast::NONE;
use crate::semantic::center::sema::Semantic;
use crate::semantic::symbol::data::kind_src::source_kind::SourceKind;

impl Semantic {
    pub fn analyze_tree(&mut self) {
        let program_node = self.nodes.last().unwrap();
        let (start, end) = program_node.usize_get();
        let len = self.edges[start..=end].len();
        for i in 0..len{
            let idx = self.edges[start..=end][i];
            if idx == NONE{continue;}
            let tok = &self.nodes[idx as usize].token;
            match tok{
                Token::StructKw => self.assign_struct(idx),
                Token::FuncKw   => self.assign_function(idx, SourceKind::Global,NONE, 0),
                _ => unreachable!()
            }
        }
        for i in 0..len{
            let idx = self.edges[start..=end][i];
            if idx == NONE{continue;}
            let tok = &self.nodes[idx as usize].token;
            match tok {
                Token::StructKw=> self.analyze_struct(idx as usize),
                Token::FuncKw =>self.analyze_function(idx as usize),
                _ => unreachable!()
            }
        }
        self.print_variable_symbol();
        if self.error.has_error{ self.output_semantic_error(); }


    }
}
