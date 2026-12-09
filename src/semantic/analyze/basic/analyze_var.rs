use crate::parser::tree::data::ast::NONE;
use crate::parser::tree::data::node::Key;
use crate::semantic::center::sema::Semantic;
use crate::semantic::symbol::data::kind_src::source_kind::LocateKind;
use crate::semantic::symbol::data::typ::Type;
use crate::semantic::symbol::StType::StType;
use crate::semantic::type_check::data::type_state::TypeState;

impl Semantic {
    pub fn analyze_var(&mut self, var_idx: usize, depth: u8) {
        let node = &self.nodes[var_idx];
        let(start, end) = node.usize_get();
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
        if edges[2] != NONE {
            let actual_ty = self.type_check(declared_ty, edges[2], depth);
            self.symbol_insert_variable(var_name_key, actual_ty, self.fn_name_key, self.scope_id, depth);
        }
    }

    pub fn analyze_update(&mut self, var_idx: usize, depth : u8) {
        let node = &self.nodes[var_idx];
        let(start, end) = node.usize_get();

        let name_node_idx = self.edges[start..=end][0] as usize;
        let name_key = self.nodes[name_node_idx].key;
        if !self.is_var_exist(name_key, depth){
            self.error_variable_not_in_this_scope(name_key);
            return;
        }

        let expr_idx = self.edges[start..=end][2];
        let declared_type = match self.look_up_var_type_state(name_key, depth){
            TypeState::UndefInt(_, _)   => StType::BType(Type::i32),
            TypeState::UndefFlt(_)      => StType::BType(Type::f64),
            TypeState::Bool(_)          => StType::BType(Type::bool),
            TypeState::Phi(_)           => StType::BType(Type::phi),
            TypeState::DefType(ty)=> StType::BType(ty),
            TypeState::SpcType(key)=> StType::SType(key),
        };


        self.type_check(&declared_type, expr_idx, depth);
    }
}
