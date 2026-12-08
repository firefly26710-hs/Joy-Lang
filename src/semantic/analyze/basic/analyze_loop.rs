use crate::parser::tree::data::ast::NONE;
use crate::parser::tree::data::node::Key;
use crate::semantic::center::sema::Semantic;
use crate::semantic::symbol::data::kind_src::source_kind::LocateKind;
use crate::semantic::symbol::data::typ::Type;
use crate::semantic::symbol::StType::StType;
use crate::semantic::type_check::data::type_state::TypeState;

impl Semantic {
    pub fn analyze_for(&mut self, stmt_idx: usize, depth: u8) {
        self.loop_count += 1;
        
        let node = &self.nodes[stmt_idx];
        let(start, end) = node.usize_get();

        let name_node_idx = self.edges[start..=end][0] as usize;
        let var_key = self.nodes[name_node_idx].key;
        self.symbol_insert_variable(var_key, TypeState::DefType(Type::i128), self.fn_name_key, self.scope_id, depth + 1);
        let i128_type = &StType::BType(Type::i128);

        let start_expr_idx = self.edges[start..=end][1];
        self.type_check(i128_type, start_expr_idx, depth);

        let end_expr_idx = self.edges[start..=end][2];
        self.type_check(i128_type, end_expr_idx, depth);

        let step_expr_idx = self.edges[start..=end][3];
        self.type_check(i128_type, step_expr_idx, depth);
        
        let scope_idx= self.edges[start..=end][4];
        self.analyze_scope(scope_idx, depth + 1);
        
        self.loop_count -= 1;
    }


    pub fn analyze_while(&mut self, kw_idx: usize, depth: u8) {
        self.loop_count += 1;
        
        let node = &self.nodes[kw_idx];
        let(start, end) = node.usize_get();

        let bool_type = &StType::BType(Type::bool);

        let expr_idx = self.edges[start..=end][0];
        self.type_check(bool_type, expr_idx, depth);
        
        let scope_idx = self.edges[start..=end][1];
        self.analyze_scope(scope_idx, depth + 1);
        
        self.loop_count -= 1;
    }

    pub fn analyze_ctn_or_brk(&mut self, stmt_data_idx : usize) {
        if self.loop_count == 0{
            self.error_out_of_loop(stmt_data_idx);
        }
    }
   
}
