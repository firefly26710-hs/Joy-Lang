use crate::parser::tree::data::ast::NONE;
use crate::semantic::center::sema::Semantic;
use crate::semantic::symbol::data::typ::Type;
use crate::semantic::symbol::st_type::StType;
use crate::semantic::type_check::data::type_state::TypeState;

impl Semantic {
    pub fn analyze_var(&mut self, var_idx: usize, depth: u8) {
        let node = &self.nodes[var_idx];
        let (start, end) = node.usize_get();
        let edges = &self.edges[start..=end];

        //name
        let var_name_key = self.nodes[edges[0] as usize].key;

        //type
        let type_key = self.nodes[edges[1] as usize].key;
        let declared_ty = if type_key == NONE {
            &StType::BType(Type::void)
        } else {
            &self.trans_to_st_type(type_key)
        };

        //type_check
        let expr_idx = edges[2];
        if expr_idx != NONE {
            let actual_ty = self.type_check(declared_ty, edges[2], depth);
            self.symbol_insert_variable(
                var_name_key,
                actual_ty,
                self.fn_name_key,
                self.scope_id,
                depth,
            );
        }
    }

    pub fn analyze_update(&mut self, var_idx: usize, depth: u8) {
        let node = &self.nodes[var_idx];
        let (start, end) = node.usize_get();

        let name_node_idx = self.edges[start..=end][0] as usize;
        let name_key = self.nodes[name_node_idx].key;
        if !self.is_var_exist(name_key, depth) {
            self.error_variable_not_in_this_scope(name_key as usize);
            return;
        }

        let expr_idx = self.edges[start..=end][2];
        let declared_type =  self.look_up_var_type_state(name_key, depth);
        let is_this_var_error = match declared_type {
            TypeState::Phi(_) => true,
            _ => false
        };

        if is_this_var_error{
            return;
        }
        let ty = declared_type.as_st_type();
        self.type_check(&ty, expr_idx, depth);

    }
}
