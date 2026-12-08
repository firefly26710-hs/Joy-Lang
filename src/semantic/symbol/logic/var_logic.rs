use crate::parser::tree::data::node::Key;
use crate::semantic::center::sema::Semantic;
use crate::semantic::symbol::data::kind_src::source_info::LocateInfo;
use crate::semantic::symbol::data::kind_src::source_kind::LocateKind;
use crate::semantic::symbol::data::typ::Type;
use crate::semantic::symbol::StType::StType;
use crate::semantic::type_check::data::type_state::TypeState;
use crate::semantic::type_check::helper::{is_in_same_set, mem_size};

impl Semantic{
    pub fn symbol_insert_function(&mut self, func_key: Key, ret_type: StType) {

        for i in 0..self.f_symbol.func_keys.len() {
            let cur_key = self.f_symbol.func_keys[i];
            if self.matches_str(func_key, cur_key) {
                self.f_symbol.ret_types.push(ret_type);
                return;
            }
        }
        panic!("No find this function");
    }

    pub fn is_var_exist(&self, var_key : Key, var_depth : u8) -> bool{
        let len = self.v_symbol.var_keys.len();
        for i in (0..len).rev(){
            let cur_var_key = self.v_symbol.var_keys[i];
            let cur_var_depth = self.v_symbol.depths[i];
            if self.matches_str(var_key, cur_var_key) && var_depth >= cur_var_depth{
                return true;
            }

        }
        false
    }

    pub fn look_up_var_type(&mut self, var_key: Key, depth : u8) -> TypeState {
        let len = self.v_symbol.var_keys.len();
        for i in (0..len).rev() {
            let cur_depth = self.v_symbol.depths[i];
            let cur_func_name_key = self.v_symbol.locate[i].fn_name;
            let cur_func_scope_id = self.v_symbol.locate[i].scope_id;
             if self.matches_str(var_key, self.v_symbol.var_keys[i])
                 //&& self.matches_str(func_name_key, cur_func_name_key) &&
                // // var_depth >= cur_depth &&
                // scope_id == cur_func_scope_id
             {
                return self.v_symbol.var_types[i];
            }
        }
        unreachable!()

    }

    pub fn symbol_insert_variable(
        &mut self,
        var_key: Key,
        var_ty: TypeState,
        fn_name_key : Key,
        scope_id    : u32,
        cur_depth: u8,
    ) {
        self.v_symbol.var_keys.push(var_key);
        self.v_symbol.var_types.push(var_ty);
        self.v_symbol
            .locate
            .push(LocateInfo::new(fn_name_key, scope_id));
        self.v_symbol.depths.push(cur_depth);
        //self.v_symbol.name_keys.push(scope_name_key);

        
    }

}


