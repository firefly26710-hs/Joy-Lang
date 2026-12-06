use crate::{semantic::center::sema::Semantic, semantic::symbol::data::btype::BType};
use crate::semantic::symbol::data::ty::Type;

impl Semantic {
    pub fn analyze_if(&mut self, kw_idx: usize, depth: u8) {
        let node = &self.nodes[kw_idx];
        let (start, end) = node.usize_get();


        let len = self.edges[start..=end].len();
        for i in 0..(len / 2) {
            let expr_idx = self.edges[start..=end][2 * i];
            let stmt_idx = self.edges[start..=end][2 * i + 1];
            self.type_check(&BType::bool, expr_idx, depth);
            
            self.analyze_scope(stmt_idx, depth + 1)
        }
        
        
    }

   
}
