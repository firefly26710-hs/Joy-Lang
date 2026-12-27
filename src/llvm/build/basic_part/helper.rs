use crate::lexer::tokenizer::source::token::Token;
use crate::llvm::codegen::Codegen;
use crate::parser::tree::data::node::Key;
use crate::semantic::symbol::data::typ::Type;
use crate::semantic::symbol::st_type::StType;
use crate::semantic::type_check::helper::mem_size;
use inkwell::types::BasicTypeEnum;
use inkwell::values::{BasicValueEnum, PointerValue};

impl<'ctx> Codegen<'ctx> {
    pub fn get_var_type(&mut self, key: Key, depth: u8) -> StType {
        let len = self.semantic.v_symbol.var_keys.len();
        for i in (0..len).rev() {
            let curr_key = self.semantic.v_symbol.var_keys[i];
            let curr_depth = self.semantic.v_symbol.depths[i];
            let fn_name = self.semantic.v_symbol.locate[i].fn_name;
            let scope_id = self.semantic.v_symbol.locate[i].scope_id;
            if self.semantic.matches_str(key, curr_key)
                && self.semantic.matches_str(fn_name, self.cur_fn_key)
                && depth == curr_depth
                && self.scope_id == scope_id
            {
                return self.semantic.v_symbol.var_types[i];
            }
        }

        unreachable!()
    }

    pub fn get_struct_index(&self, name_key: Key) -> usize {
        for (i, key) in self.semantic.s_symbol.name_keys.iter().enumerate() {
            if self.semantic.matches_str(name_key, *key) {
                return i;
            }
        }
        usize::MAX
    }

    pub fn get_var_ptr(&self, input_key: Key, depth: u8) -> PointerValue<'ctx> {
        for (i, _) in self.variables.iter().enumerate().rev() {
            let curr_key = self.semantic.v_symbol.var_keys[i];
            let curr_depth = self.semantic.v_symbol.depths[i];
            let fn_name = self.semantic.v_symbol.locate[i].fn_name;
            let scope_id = self.semantic.v_symbol.locate[i].scope_id;
            if self.semantic.matches_str(input_key, curr_key)
                && self.semantic.matches_str(fn_name, self.cur_fn_key)
                && depth == curr_depth
                && self.scope_id == scope_id
            {
                return self.variables[i];
            }
        }

        panic!("Can't find variable {:?}", input_key)
    }

    pub fn get_type_context(&self, ty: &StType) -> BasicTypeEnum<'ctx> {
        match ty {
            StType::BType(ty) => match ty {
                Type::i8 => self.context.i8_type().into(),
                Type::i16 => self.context.i16_type().into(),
                Type::i32 => self.context.i32_type().into(),
                Type::i64 => self.context.i64_type().into(),
                Type::i128 => self.context.i128_type().into(),
                Type::bool => self.context.bool_type().into(),
                Type::f32 => self.context.f32_type().into(),
                Type::f64 => self.context.f64_type().into(),
                _ => panic!("wtf is this type : {:?}", ty),
            },
            StType::SType(_) => self
                .context
                .ptr_type(inkwell::AddressSpace::default())
                .into(),
        }
    }

    pub fn extend_int(
        &self,
        declared_type: &Type,
        expr: BasicValueEnum<'ctx>,
    ) -> BasicValueEnum<'ctx> {
        let target_ty = self
            .get_type_context(&StType::BType(*declared_type))
            .into_int_type();
        if target_ty == expr.get_type().into_int_type() {
            return expr;
        }

        let extend_val = self
            .builder
            .build_int_s_extend(expr.into_int_value(), target_ty, "int_ext")
            .unwrap();
        extend_val.into()
    }

    pub fn extend_flt(
        &self,
        declared_type: &Type,
        expr: BasicValueEnum<'ctx>,
    ) -> BasicValueEnum<'ctx> {
        let target_ty = self
            .get_type_context(&StType::BType(*declared_type))
            .into_float_type();
        if target_ty == expr.get_type().into_float_type() {
            return expr;
        }

        let extend_val = self
            .builder
            .build_float_ext(expr.into_float_value(), target_ty, "flt_ext")
            .unwrap();
        extend_val.into()
    }

    pub fn is_int(&self, ty: &Type) -> bool {
        let weight = mem_size(ty);
        if weight > 0 && weight < 10 {
            true
        } else {
            false
        }
    }

    pub fn is_flt(&self, ty: &Type) -> bool {
        let weight = mem_size(ty);
        if weight > 10 && weight < 20 {
            true
        } else {
            false
        }
    }

    pub fn is_bool(&self, ty: &Type) -> bool {
        let weight = mem_size(ty);
        if weight == 0 { true } else { false }
    }
}

pub fn is_comparison_op(tok: &Token) -> bool {
    matches!(
        tok,
        Token::EqEq | Token::NotEq | Token::Grt | Token::Les | Token::GrtEq | Token::LesEq
    )
}

pub fn is_binary_op(tok: &Token) -> bool {
    matches!(tok, Token::LogicAnd | Token::LogicOr)
}

pub fn is_expr(tok: &Token) -> bool {
    matches!(
        tok,
        Token::Int | Token::Float | Token::True | Token::False | Token::Sub
    )
}
