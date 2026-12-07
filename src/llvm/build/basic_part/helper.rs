use crate::lexer::tokenizer::source::token::Token;
use crate::llvm::codegen::Codegen;
use crate::parser::tree::data::node::Key;
use crate::semantic::symbol::data::kind_src::source_kind::SourceKind;
use crate::semantic::symbol::data::typ::Type;
use crate::semantic::type_check::helper::mem_size;
use inkwell::types::BasicTypeEnum;
use inkwell::values::{BasicValueEnum, PointerValue};
use crate::semantic::symbol::StType::StType;
use crate::semantic::type_check::data::type_state::TypeState;

impl<'ctx> Codegen<'ctx>{
    pub fn get_var_type(&mut self, key : Key, depth : u8) -> Option<StType> {
        let len = self.semantic.v_symbol.var_keys.len();
        for i in (0..len).rev(){
            let curr_key = self.semantic.v_symbol.var_keys[i];
            let curr_depth = self.semantic.v_symbol.source_infos[i].depth; 
            if self.semantic.matches_str(key, curr_key) && depth == curr_depth{
                    return Some(self.semantic.v_symbol.var_types[i].as_st_type());
            }
        }

        None
    }

    pub fn get_struct_index(&self, name_key : Key) -> usize{
        for (i, key ) in self.semantic.s_symbol.name_keys.iter().enumerate(){
            if self.semantic.matches_str(name_key, *key){
                return i;
            }
        }
        usize::MAX
    }

    pub fn get_param_type_start(&self, name_key : Key) -> usize{
        // let (a_start, a_end) = self.semantic.intervals[name_key as usize].get();
        let len = self.semantic.v_symbol.var_types.len();
        // let input = &self.semantic.input[a_start..a_end];

        for i in 0..len {
            let scope_kind = &self.semantic.v_symbol.source_infos[i].kind;
            if !matches!(scope_kind, SourceKind::Fn)
                || matches!(scope_kind, SourceKind::Local | SourceKind::Global)
            {
                continue;
            }

            let src_name_key = self.semantic.v_symbol.name_keys[i];
            if self.semantic.matches_str(name_key ,src_name_key){
                return i;
            }
        }

        usize::MAX
    }

    pub fn get_var_ptr(&self, input_key : Key) -> PointerValue<'ctx>{
        for (i, key) in self.semantic.v_symbol.var_keys.iter().enumerate(){
            if self.semantic.matches_str(input_key, *key){
                return self.variables[i];
            }
        }


        panic!("Can't find variable")
    }
    
    pub fn get_type_context(&self, ty : &StType) -> BasicTypeEnum<'ctx>{
        match ty {
            StType::BType(ty) => match ty {
                Type::i8   => self.context.i8_type().into(),
                Type::i16  => self.context.i16_type().into(),
                Type::i32  => self.context.i32_type().into(),
                Type::i64  => self.context.i64_type().into(),
                Type::i128 => self.context.i128_type().into(),
                Type::bool => self.context.bool_type().into(),
                Type::f32  => self.context.f32_type().into(),
                Type::f64  => self.context.f64_type().into(),
                _ => panic!("wtf is this type : {:?}", ty)
            }
            StType::SType(_) => {
                self.context.ptr_type(inkwell::AddressSpace::default()).into()
            }
        }
    }

    pub fn extend_int(&self, declared_type : &Type, expr: BasicValueEnum<'ctx>) -> BasicValueEnum<'ctx>{
        let target_ty = self.get_type_context(&StType::BType(*declared_type)).into_int_type();
        if target_ty == expr.get_type().into_int_type(){
            return expr;
        }
        
        
        let extend_val = self
            .builder
            .build_int_s_extend(expr.into_int_value(), target_ty, "int_ext").unwrap();
        extend_val.into()
    }

    pub fn extend_flt(&self, declared_type : &Type, expr : BasicValueEnum<'ctx>) -> BasicValueEnum<'ctx>{
        let target_ty = self.get_type_context(&StType::BType(*declared_type)).into_float_type();
        if target_ty == expr.get_type().into_float_type(){
            return expr;
        }
        
        let extend_val = self
            .builder
            .build_float_ext(expr.into_float_value(), target_ty, "flt_ext").unwrap();
        extend_val.into()
    }

    pub fn is_int(&self, ty : &Type) -> bool{
        let weight = mem_size(ty);
        if weight > 0 && weight < 10{true}
        else{false}
    }

    pub fn is_flt(&self, ty : &Type) -> bool{
        let weight = mem_size(ty);
        if weight > 10 && weight < 20{true}
        else{false}
    }
    
    pub fn is_bool(&self, ty : &Type) -> bool{
        let weight = mem_size(ty);
        if weight == 0{true}
        else{false}
    }

}

pub fn is_comparison_op(tok : &Token) -> bool{
    matches!(tok, Token::EqEq   | Token::NotEq | Token::Grt | Token::Les| Token::GrtEq  | Token::LesEq )
}

pub fn is_binary_op(tok : &Token) -> bool{
    matches!(tok, Token::LogicAnd | Token::LogicOr)
}

pub fn is_expr(tok : &Token) -> bool{
    matches!(tok, Token::Int| Token::Float | Token::True | Token::False | Token::Sub)
}