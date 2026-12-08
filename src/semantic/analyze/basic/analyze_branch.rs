use crate::{semantic::center::sema::Semantic, semantic::symbol::data::typ::Type};
use crate::parser::tree::data::node::Key;
use crate::semantic::symbol::StType::StType;

impl Semantic {
    pub fn analyze_if(&mut self, kw_idx: usize, depth: u8) {
        let node = &self.nodes[kw_idx];
        let (start, end) = node.usize_get();


        let len = self.edges[start..=end].len();
        for i in 0..(len / 2) {
            let expr_idx = self.edges[start..=end][2 * i];
            let stmt_idx = self.edges[start..=end][2 * i + 1];
            let bool_type = StType::BType(Type::bool);
            self.type_check(&bool_type, expr_idx, depth);
            
            self.analyze_scope(stmt_idx, depth + 1)
        }
        
        
    }

   
}
