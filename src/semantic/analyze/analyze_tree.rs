use crate::parser::tree::data::ast::NONE;
use crate::semantic::center::sema::Semantic;

impl Semantic {
    pub fn analyze_tree(&mut self) {
        let program_node = self.nodes.last().unwrap();
        let (start, end) = program_node.usize_get();
        let len = self.edges[start..=end].len();
        for i in 0..len{
            if self.edges[start..=end][i] == NONE{continue;}
            self.assign_function(self.edges[start..=end][i]);
        }
        for i in 0..len{
            if self.edges[start..=end][i] == NONE{continue;}
            self.analyze_function(self.edges[start..=end][i] as usize);
        }
        if self.error.has_error{ self.output_semantic_error(); }


    }
}
