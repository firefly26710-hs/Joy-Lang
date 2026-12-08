use crate::parser::tree::data::node::Key;
use crate::semantic::center::sema::Semantic;
use crate::semantic::symbol::data::kind_src::source_info::SourceInfo;
use crate::semantic::symbol::data::kind_src::source_kind::SourceKind;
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
            let cur_var_depth = self.v_symbol.source_infos[i].depth;
            if self.matches_str(var_key, cur_var_key) && var_depth >= cur_var_depth{
                return true;
            }

        }
        false
    }

    pub fn look_up_var_type(&mut self, var_key: Key, declared_type : &StType, var_depth: u8) -> TypeState {
        let len = self.v_symbol.var_keys.len();
        for i in (0..len).rev() {
            let cur_depth = self.v_symbol.source_infos[i].depth;
            if self.matches_str(var_key, self.v_symbol.var_keys[i]) && var_depth >= cur_depth {
                if matches!(declared_type, StType::BType(Type::void)){
                    return self.v_symbol.var_types[i];
                }
                let var_type = self.v_symbol.var_types[i];
                match declared_type{
                    StType::BType(dec_ty) => match var_type{
                        TypeState::UndefInt(key, is_neg) => {
                            let int_type = &self.parse_int_type(key, is_neg);
                            if !is_in_same_set(dec_ty, int_type){
                                self.error_variable_mismatch_type(var_key, declared_type, &var_type.as_st_type());
                                return TypeState::Phi(var_key);
                            }
                            if mem_size(dec_ty) < mem_size(int_type){
                                self.error_variable_out_of_range(var_key, dec_ty);
                                return TypeState::Phi(var_key);
                            }
                            self.v_symbol.var_types[i] = TypeState::DefType(*dec_ty);
                            return self.v_symbol.var_types[i];
                            
                        },
                        TypeState::UndefFlt(key) =>{
                            let int_type = &self.parse_flt_type(key);
                            if !is_in_same_set(dec_ty, int_type){
                                self.error_variable_mismatch_type(var_key, declared_type, &var_type.as_st_type());
                                return TypeState::Phi(var_key);
                            }
                            if mem_size(dec_ty) < mem_size(int_type){
                                self.error_variable_out_of_range(var_key, dec_ty);
                                return TypeState::Phi(var_key);
                            }
                            self.v_symbol.var_types[i] = TypeState::DefType(*dec_ty);
                            return self.v_symbol.var_types[i];
                        },
                        TypeState::Bool(_) => {
                            let ty = &Type::bool;
                            if !is_in_same_set(dec_ty, ty){
                                self.error_variable_mismatch_type(var_key, declared_type, &var_type.as_st_type());
                                return TypeState::Phi(var_key);
                            }
                            if mem_size(dec_ty) < mem_size(ty){
                                self.error_variable_out_of_range(var_key, dec_ty);
                                return TypeState::Phi(var_key);
                            }
                            self.v_symbol.var_types[i] = TypeState::DefType(*dec_ty);
                            return self.v_symbol.var_types[i];
                        },
                        TypeState::DefType(ty) => {
                            if !is_in_same_set(dec_ty, &ty){
                                self.error_variable_mismatch_type(var_key, declared_type, &var_type.as_st_type());
                                return TypeState::Phi(var_key);
                            }
                            if mem_size(dec_ty) < mem_size(&ty){
                                self.error_variable_out_of_range(var_key, dec_ty);
                                return TypeState::Phi(var_key);
                            }
                            self.v_symbol.var_types[i] = TypeState::DefType(*dec_ty);
                            return self.v_symbol.var_types[i];
                        },
                        TypeState::SpcType(_) => {
                            self.error_variable_mismatch_type(var_key, declared_type, &var_type.as_st_type());
                            return TypeState::Phi(var_key)
                        }
                        TypeState::Phi(_) => {
                            return TypeState::Phi(var_key);
                        },
                    },
                    StType::SType(dec_key) => match var_type{
                        TypeState::SpcType(key) => {
                            if !self.matches_str(*dec_key, key){
                                self.error_variable_mismatch_type(var_key, declared_type, &var_type.as_st_type()); 
                            }
                            return TypeState::SpcType(key);
                        }
                        TypeState::Phi(key) => {
                            return TypeState::Phi(key)
                        },
                        _ => {
                            self.error_variable_mismatch_type(var_key, declared_type, &var_type.as_st_type());
                            return TypeState::Phi(var_key)
                        }
                        
                    }
                }
                
            }
        }

        let func_source = &self.f_symbol.src_infos[self.cur_fn_id as usize];
        match func_source.kind{
            SourceKind::Global => {
                self.error_variable_not_in_this_scope(var_key);
                TypeState::Phi(var_key)
            },
            SourceKind::Struct => {
                let struct_name_key = self.f_symbol.src_name_keys[self.cur_fn_id as usize];
                for key in &self.s_symbol.name_keys{
                    if self.matches_str(struct_name_key, key.clone()){
                        let (start, end) = self.get_range(struct_name_key).get();
                        for (j, p_key) in self.s_symbol.m_names[start..=end].iter().enumerate(){
                            if self.matches_str(var_key, *p_key){
                                return self.s_symbol.m_types[start..=end][j].as_type_state();
                            }
                        }
                    }
                }
                self.error_variable_not_in_this_scope(var_key);
                TypeState::Phi(var_key)
            },
            _ => unreachable!()
        }



    }

    pub fn symbol_insert_variable(
        &mut self,
        var_key: Key,
        var_ty: TypeState,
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


