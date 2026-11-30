use crate::llvm::codegen::Codegen;
use inkwell::types::BasicTypeEnum;
use inkwell::values::{BasicValueEnum, PointerValue};
use crate::lexer::tokenizer::source::token::Token;
use crate::parser::tree::data::ast::{NodeIdx, NONE};
use crate::parser::tree::data::node::Key;
use crate::semantic::symbol::data::ty::Type;


impl<'ctx> Codegen<'ctx>{
    pub fn build_stmts(&mut self, stmts_idx : NodeIdx, depth : u8){
        if stmts_idx == NONE{return;}
        let (a_start, a_end) = self.semantic.nodes[stmts_idx as usize].usize_get();
        let len = self.semantic.edges[a_start..=a_end].len();

        for i in 0..len{
            let kw_idx = self.semantic.edges[a_start..=a_end][i];
            if kw_idx == NONE{continue;}
            let tok = &self.semantic.nodes[kw_idx as usize].token;
            let (b_start, b_end) = self.semantic.nodes[kw_idx as usize].usize_get();
            match tok{
                Token::VarKw => self.build_var_stmt(b_start, b_end, depth),
                Token::UpdateKw =>self.build_update_data(b_start, b_end, depth),
                Token::IfKw =>self.build_if_stmt(b_start, b_end , depth),
                Token::RetKw => self.build_ret_stmt(b_start, b_end, depth),
                Token::CallKw => self.build_call_stmt(b_start, b_end, depth),
                Token::ForKw =>self.build_for_stmt(b_start, b_end, depth),
                Token::WhileKw =>self.build_while_stmt(b_start, b_end, depth),
                Token::PrintKw => self.build_print_stmt(b_start, b_end, depth),
                Token::BrkKw => self.build_brk_stmt(),
                Token::CtnKw => self.build_ctn_stmt(),
                Token::Scope=> self.build_stmts(kw_idx, depth + 1),
                _ => panic!("Unknown Stmt : {:?}", tok)
            }
        }

    }



    pub fn build_update_data(&mut self ,start: usize, end: usize, depth : u8){


        let edges = &self.semantic.edges[start..=end];
        let name_node = &self.semantic.nodes[edges[0] as usize];
        let expr_idx = edges[2] as usize;

        let key = name_node.key;
        let (s_start, s_end) = self.get_str_interval(key);

        let var_ptr = self.get_var_ptr(key);
        let ty = &self.get_var_type(key, depth);

        let ty_context = self.get_type_context(ty);

        let name_str = &self.semantic.input[s_start as usize..s_end as usize];
        let prev_val = self.builder.build_load(ty_context, var_ptr, name_str).unwrap();
        let rhs_val = self.build_expr(expr_idx, ty, depth);


        let op_tok = &self.semantic.nodes[self.semantic.edges[start..=end][1] as usize].token;
        if matches!(op_tok.clone(), Token::Eq){
            self.builder.build_store(var_ptr, rhs_val).unwrap();
            return;
        }


        let new_val : BasicValueEnum = match (prev_val, rhs_val){
            (BasicValueEnum::IntValue(l), BasicValueEnum::IntValue(r)) => match op_tok{
                Token::AddEq => self.builder.build_int_add(l, r, "add_tmp").unwrap().into(),
                Token::SubEq => self.builder.build_int_sub(l, r, "sub_tmp").unwrap().into(),
                Token::MulEq => self.builder.build_int_mul(l, r, "mul_tmp").unwrap().into(),
                Token::DivEq => self.builder.build_int_signed_div(l, r, "div_tmp").unwrap().into(),
                Token::ModEq => self.builder.build_int_signed_rem(l, r, "rem_tmp").unwrap().into(),
                _ => panic!("Expected Op : {:?}", op_tok)
            },
            (BasicValueEnum::FloatValue(l), BasicValueEnum::FloatValue(r)) => match op_tok{
                Token::AddEq => self.builder.build_float_add(l, r, "add_tmp").unwrap().into(),
                Token::SubEq => self.builder.build_float_sub(l, r, "sub_tmp").unwrap().into(),
                Token::MulEq => self.builder.build_float_mul(l, r, "mul_tmp").unwrap().into(),
                Token::DivEq => self.builder.build_float_div(l, r, "div_tmp").unwrap().into(),
                Token::ModEq => self.builder.build_float_rem(l, r, "rem_tmp").unwrap().into(),
                _ => panic!("Expected Op : {:?}", op_tok)
            }
            _ => unreachable!()
        };

        self.builder.build_store(var_ptr, new_val).unwrap();

    }

    pub fn build_print_stmt(&mut self, start: usize, end: usize, depth : u8){
        let print_func = match self.module.get_function("printf") {
            Some(func) => func,
            None => {
                let i32_type = self.context.i32_type();
                let i8_ptr_type = self.context.ptr_type(inkwell::AddressSpace::default());
                let print_type = i32_type.fn_type(&[i8_ptr_type.into()], true);
                self.module.add_function("printf", print_type, None)
            }
        };

        let edges = &self.semantic.edges[start..=end];
        let type_idx = edges[0];
        let expr_idx = edges[1];

        let key = self.get_node(type_idx).key;
        let ty= &self.semantic.type_mapping(key);

        let format = match ty{
            Type::i32 | Type::bool    => "%d",
            Type::f64    			  => "%f",
            _ => unreachable!()
        };

        let expr_val = self.build_expr(expr_idx as usize, ty, depth);
        let format_str = self.builder.build_global_string_ptr(
            format, "print_fmt"
        ).unwrap();
        self.builder.build_call(
            print_func,
            &[
                format_str.as_pointer_value().into(),
                expr_val.into()
            ],
            "print_call"
        ).unwrap();

    }


    pub fn get_var_ptr(&self, input_key : Key) -> PointerValue<'ctx>{
        for (i, key) in self.semantic.v_symbol.var_keys.iter().enumerate(){
            if self.semantic.matches_str(input_key, *key){
                return self.variables[i];
            }
        }

        panic!("Can't find variable")
    }


}


