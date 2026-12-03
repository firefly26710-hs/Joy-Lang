use crate::lexer::tokenizer::source::interval::Interval;
use crate::parser::tree::data::ast::NONE;
use crate::parser::tree::data::node::Key;
use crate::semantic::center::sema::Semantic;
use crate::semantic::symbol::data::kind_src::source_info::SourceInfo;
use crate::semantic::symbol::data::kind_src::source_kind::SourceKind;
use crate::semantic::symbol::data::ty::Type;
use crate::semantic::type_check::data::type_state::TypeState;

impl Semantic{
    pub fn symbol_insert_function(&mut self, func_key: Key, ret_type: Type) {
        for i in 0..self.f_symbol.func_keys.len() {
            let cur_key = self.f_symbol.func_keys[i];
            if self.matches_str(func_key, cur_key) {
                self.f_symbol.ret_types.push(ret_type.clone());
                return;
            }
        }
        panic!("No find this function");
    }

    pub fn is_var_exist(&self, var_key : Key, var_depth : u8) -> bool{
        let len = self.v_symbol.var_keys.len();
        for i in (0..len).rev(){
            let cur_var_key = self.v_symbol.var_keys[i];
            let cur_var_depth = self.v_symbol.source_infos[i].depth;
            if self.matches_str(var_key, cur_var_key) && var_depth >= cur_var_depth{
                return true;
            }

        }
        false
    }

    pub fn look_up_var_type(&mut self, var_key: Key, var_depth: u8) -> TypeState {
        let len = self.v_symbol.var_keys.len();
        for i in (0..len).rev() {
            let cur_depth = self.v_symbol.source_infos[i].depth;
            if self.matches_str(var_key, self.v_symbol.var_keys[i]) && var_depth >= cur_depth {
                let ty = &self.v_symbol.var_types[i];
                return TypeState::Stable(ty.clone());
            }
        }
        
        
        self.error_variable_not_in_this_scope(var_key);
        TypeState::Phi(var_key)
    }

    pub fn symbol_insert_variable(
        &mut self,
        var_key: Key,
        var_ty: Type,
        source_kind : SourceKind,
        scope_name_key: Key,
        cur_depth: u8,
    ) {
        self.v_symbol.var_keys.push(var_key);
        self.v_symbol.var_types.push(var_ty);
        self.v_symbol
            .source_infos
            .push(SourceInfo::new(source_kind, cur_depth));
        self.v_symbol.name_keys.push(scope_name_key);

        
    }

}