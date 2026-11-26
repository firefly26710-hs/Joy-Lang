use crate::semantic::center::sema::Semantic;
use crate::semantic::symbol::data::stmt_kind::StmtKind;

impl Semantic {
    pub fn analyze_tree(&mut self) {
        let program_node = self.nodes.last().unwrap();
        let (start, end) = program_node.usize_get();
        let len = self.edges[start..=end].len();

        for i in 0..len{
            self.assign_function(self.edges[start..=end][i]);
        }
        if self.error.has_error{ self.output_semantic_error(); }
        for i in 0..len{
            self.analyze_function(self.edges[start..=end][i] as usize, 1);
        }
        if self.error.has_error{ self.output_semantic_error(); }


    }
}
