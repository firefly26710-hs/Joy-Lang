use crate::semantic::center::sema::Semantic;
use crate::semantic::type_check::data::type_state::TypeState;

impl Semantic {
    pub fn analyze_struct_call(&mut self, call_idx: usize, depth: u8) -> TypeState {
        let (start, end) = self.nodes[call_idx].usize_get();
        let edge = &self.edges[start..=end];
        let len = self.edges[start..=end].len();

        let name_node = &self.nodes[edge[0] as usize];
        let name_key = name_node.key;

        if !self.is_struct_exist(name_key) {
            self.error_special_type_not_found(name_key as usize);
            return TypeState::Phi(name_key);
        }
        let has_member = len > 1;
        if has_member {
            let range = [start + 1, end];
            self.check_struct_member_call(name_key, range, depth);
        }

        TypeState::SpcType(name_key)
    }
}
