use crate::parser::tree::data::ast::NONE;
use crate::parser::tree::data::node::Key;
use crate::semantic::center::sema::Semantic;
use crate::semantic::type_check::data::type_state::TypeState;

impl Semantic{
    pub fn analyze_struct_call(&mut self, call_idx : usize, depth : u8) -> TypeState{
        let (start, end) = self.nodes[call_idx].usize_get();
        let edge = &self.edges[start..=end];
        let len = self.edges[start..=end].len();

        let name_node = &self.nodes[edge[0] as usize];
        let name_key = name_node.key;

        if !self.is_struct_exist(name_key){
            panic!("This struct not exist");
            return TypeState::Phi(name_key);
        }

        let has_member = len > 1;
        if has_member{
            let range = [start, end];
            self.check_struct_member_type(name_key, range, depth);
        }


        TypeState::SpcType(name_key)

    }


}