use crate::llvm::codegen::Codegen;
use inkwell::types::BasicTypeEnum;
use inkwell::values::BasicValueEnum;
use inkwell::{AddressSpace, FloatPredicate, IntPredicate};
use crate::lexer::tokenizer::source::token::Token;
use crate::parser::tree::data::ast::NONE;
use crate::semantic::symbol::data::typ::Type;
use crate::semantic::symbol::StType::StType;

impl<'ctx>Codegen<'ctx>{

    pub fn build_expr(&mut self, expr_idx : usize, target_ty : &StType, depth : u8) -> BasicValueEnum<'ctx>{
        let expr = self.get_expr(expr_idx, depth);
        match target_ty{
            StType::BType(any) => match any{
                _ if self.is_int(any) => self.extend_int(any, expr),
                _ if self.is_flt(any) => self.extend_flt(any, expr),
                _ if self.is_bool(any)=> expr,
                _ => unreachable!()
            },
            StType::SType(key) => expr
        }

    }
    fn get_expr(&mut self, expr_idx : usize, depth : u8) -> BasicValueEnum<'ctx>{
        let tok = self.semantic.nodes[expr_idx].token.clone();
        let key = self.semantic.nodes[expr_idx].key;
        let (start, end) = self.semantic.nodes[expr_idx].u32_get();
        if matches!(tok, Token::FnCallKw){
           return self.build_fn_call(start, end, depth)
        }

        if matches!(tok, Token::StructCallKw){
            return self.build_struct_call(start, end, depth);
        }




        match(start, end){
            (NONE, NONE) => match tok{
                Token::Int => {
                    let (a_start, a_end) = self.semantic.intervals[key as usize].get();
                    let ty =& self.semantic.parse_int_type(key, false);
                    let int_ty = self.int_type_mapping(ty);
                    let var_str = &self.semantic.input[a_start..a_end];

                    let integer : u128 = var_str.parse().unwrap();
                    let two_parts = [integer as u64, (integer >> 64) as u64];
                    int_ty.const_int_arbitrary_precision(&two_parts).into()

                }
                Token::Float => {
                    let (a_start, a_end) = self.semantic.intervals[key as usize].get();
                    let ty = &self.semantic.parse_flt_type(key);
                    let flt_ty = self.flt_type_mapping(ty);
                    let var_str = &self.semantic.input[a_start..a_end];
                    let float : f64 = var_str.parse().unwrap();
                    flt_ty.const_float(float).into()
                },
                Token::Ident => {
                    let (a_start, a_end) = self.semantic.intervals[key as usize].get();

                    let var_type = &self.get_var_type(key, depth);
                    match var_type{
                        Some(ty) => {
                            let alloc = self.get_var_ptr(key);
                            let basic_ty: BasicTypeEnum<'ctx> = self.identifier_type_mapping(ty);
                            let name_str = &self.semantic.input[a_start ..a_end];
                            self.builder.build_load(basic_ty, alloc, name_str).unwrap()
                        }
                        None => {
                            if self.in_struct{
                                for (i, n_key) in self.semantic.s_symbol.name_keys.iter().enumerate(){
                                    if self.semantic.matches_str(self.struct_key, *n_key){
                                        let (start, end) = self.semantic.s_symbol.range[i].get();
                                        for (j ,m_key) in self.semantic.s_symbol.m_names[start..=end].iter().enumerate(){
                                            if self.semantic.matches_str(key, *m_key){
                                                let struct_type = self.cur_struct_type.unwrap();
                                                let self_ptr = self
                                                    .current_fn.unwrap()
                                                    .get_nth_param(0)
                                                    .unwrap()
                                                    .into_pointer_value();
                                                let ty = self.semantic.s_symbol.m_types[start..=end][j];
                                                let context_ty = self.get_type_context(&ty);
                                                let m_ptr = self
                                                    .builder
                                                    .build_struct_gep(struct_type, self_ptr, j as u32, "field.ptr")
                                                    .unwrap();

                                                let m_val = self
                                                    .builder
                                                    .build_load(context_ty, m_ptr, "field.val")
                                                    .unwrap();

                                                return m_val;
                                            }
                                        }
                                    }
                                }
                            }
                            panic!("cannot find this value in expr")
                        }

                    }





                },

                    Token::True => {
                        let bool_ty = self.context.bool_type();
                        bool_ty.const_int(1, true).into()
                    },
                    Token::False => {
                        let bool_ty = self.context.bool_type();
                        bool_ty.const_int(0, false).into()
                    }
                
                    _ => unreachable!()
                },
                (start, end) =>{
                    let childs = &self.semantic.edges[start as usize..=end as usize];
                    match (childs[0], childs[1]){
                        (NONE, r_idx) => {
                            let rhs = self.get_expr(r_idx as usize, depth);
                            match tok{
                                Token::Sub => match rhs{
                                    BasicValueEnum::IntValue(i_val) => {
                                       self.builder.build_int_neg(i_val, "Neg_Int").unwrap().into()
                                    },
                                    BasicValueEnum::FloatValue(f_val) => {
                                        self.builder.build_float_neg(f_val, "Neg_Float").unwrap().into()
                                    },
                                    _ => unreachable!()
                                },
                                Token::LogicNot => match rhs{
                                    BasicValueEnum::IntValue(i_val) => {
                                        self.builder.build_not(i_val,"Not_Val").unwrap().into()
                                    }
                                    _ => unreachable!()
                                }
                                _ => unreachable!()
                            }
                        },
                        (_, _) => {
                            let idxs = &self.semantic.edges[start as usize..=end as usize];
                            let lhs_idx = idxs[0] as usize;
                            let rhs_idx = idxs[1] as usize;

                            if matches!(tok, Token::Dot){
                                let ptr_type = self.context.ptr_type(AddressSpace::default());
                                let rhs_tok = &self.semantic.nodes[rhs_idx].token;
                                match rhs_tok{
                                    Token::Ident => {
                                        let var_key = self.semantic.nodes[lhs_idx].key;
                                        let var_type = self
                                            .semantic
                                            .look_up_var_type(var_key, &StType::BType(Type::void), depth)
                                            .as_st_type();
                                        let struct_key = match var_type {
                                            StType::SType(key) => key,
                                            _ => unreachable!()
                                        };
                                        let (s_start, s_end) = self.semantic.intervals[struct_key as usize].get();
                                        let name = &self.semantic.input[s_start..s_end];
                                        let struct_type = self.context.get_struct_type(name).unwrap();
                                        let var_ptr = self.get_var_ptr(var_key);
                                        let inst_ptr = self
                                            .builder
                                            .build_load(ptr_type, var_ptr, "inst.ptr")
                                            .unwrap()
                                            .into_pointer_value();

                                        let struct_idx = self.get_struct_index(struct_key);
                                        let rhs_key = self.semantic.nodes[rhs_idx].key;
                                        let (m_start, m_end) = self
                                            .semantic.s_symbol.range[struct_idx].get();
                                        let len = self.semantic.s_symbol.m_names[m_start..=m_end].len();
                                        for i in 0..len{
                                            let cur_m_key = self.semantic.s_symbol.m_names[m_start..=m_end][i];
                                            if self.semantic.matches_str(rhs_key, cur_m_key){
                                                let member_ptr = self
                                                    .builder
                                                    .build_struct_gep(struct_type, inst_ptr, i as u32, "member_ptr")
                                                    .unwrap();
                                                let st_type = self.semantic.s_symbol.m_types[m_start..=m_end][i];
                                                let type_context = self.get_type_context(&st_type);
                                                return self.builder.build_load(type_context, member_ptr, "member_val").unwrap();
                                            }
                                        }
                                    },
                                    Token::FuncKw=> todo!(),
                                    _ => unreachable!()
                                }


                            }

                            let lhs = self.get_expr(lhs_idx, depth);
                            let rhs = self.get_expr(rhs_idx, depth);

                            match(lhs, rhs){
                                (BasicValueEnum::IntValue(mut l), BasicValueEnum::IntValue(mut r)) => {
                                    let l_width = l.get_type().get_bit_width();
                                    let r_width = r.get_type().get_bit_width();
                                    if l_width > r_width{r = self.builder.build_int_s_extend(r, l.get_type(), "rext").unwrap();}
                                    if l_width < r_width{l = self.builder.build_int_s_extend(l, r.get_type(), "lext").unwrap();}

                                    match tok{
                                        Token::Add => {
                                           self.builder.build_int_add(l, r, "Int_Add").unwrap().into()
                                        },
                                        Token::Sub => {
                                            self.builder.build_int_sub(l, r, "Int_Sub").unwrap().into()
                                        },
                                        Token::Mul => {
                                            self.builder.build_int_mul(l, r, "Int_Mul").unwrap().into()
                                        },
                                        Token::Div    => {
                                            self.builder.build_int_signed_div(l, r, "Int_Div").unwrap().into()
                                        },
                                        Token::Mod    => {
                                            self.builder.build_int_signed_rem(l, r, "Int_Mod").unwrap().into()
                                        },
                                        Token::Les    => {
                                            self.builder.build_int_compare(
                                                IntPredicate::SLT,
                                                l, r,
                                                "Int_Lesser"
                                            ).unwrap().into()
                                        },
                                        Token::Grt => {
                                            self.builder.build_int_compare(
                                            IntPredicate::SGT,
                                                    l, r,
                                                "Int_Greater"
                                            ).unwrap().into()
                                        },
                                        Token::LesEq => {
                                            self.builder.build_int_compare(
                                                IntPredicate::SLE,
                                                l, r,
                                                "Int_LesEq"
                                            ).unwrap().into()
                                        },
                                        Token::GrtEq => {
                                            self.builder.build_int_compare(
                                                IntPredicate::SGE,
                                                l, r,
                                                "Int_GrtEq"
                                            ).unwrap().into()
                                        },
                                        Token::EqEq => {
                                            self.builder.build_int_compare(
                                                IntPredicate::EQ,
                                                l, r,
                                                "Int_EqEq"
                                            ).unwrap().into()
                                        },
                                        Token::NotEq => {
                                            self.builder.build_int_compare(
                                                IntPredicate::NE,
                                                l, r,
                                                "Int_NEq"
                                            ).unwrap().into()
                                        }
                                        Token::LogicAnd => {
                                            self.builder.build_and(l, r, "Bool_And").unwrap().into()
                                        },
                                        Token::LogicOr => {
                                            self.builder.build_or(l, r, "Bool_Or").unwrap().into()
                                        }
                                        _ => unreachable!()
                                    }
                                },
                                (BasicValueEnum::FloatValue(mut l), BasicValueEnum::FloatValue(mut r)) => {
                                    let l_width = l.get_type().get_bit_width();
                                    let r_width = r.get_type().get_bit_width();
                                    if l_width > r_width{r = self.builder.build_float_ext(r, l.get_type(), "flt_rext").unwrap();}
                                    if l_width < r_width{l = self.builder.build_float_ext(l, r.get_type(), "flt_lext").unwrap();}

                                    match tok{
                                        Token::Add =>{
                                            self.builder.build_float_add(l, r, "Float_Add").unwrap().into()
                                        },
                                        Token::Sub =>{
                                            self.builder.build_float_sub(l, r, "Float_Sub").unwrap().into()
                                        },
                                        Token::Mul    =>{
                                            self.builder.build_float_mul(l, r, "Float_Mul").unwrap().into()
                                        },
                                        Token::Div    => {
                                            self.builder.build_float_div(l, r, "Float_Div").unwrap().into()
                                        },
                                        Token::Mod    => {
                                            self.builder.build_float_rem(l, r,"Float_Mod").unwrap().into()                                    },
                                        Token::Les    => {
                                            self.builder.build_float_compare(
                                                FloatPredicate::OLT,
                                                l, r,
                                                "Float_Lesser"
                                            ).unwrap().into()
                                        },
                                        Token::Grt => {
                                            self.builder.build_float_compare(
                                                FloatPredicate::OGT,
                                                    l, r,
                                                "Float_Greater"
                                            ).unwrap().into()
                                        },
                                        Token::LesEq => {
                                            self.builder.build_float_compare(
                                                FloatPredicate::OLE,
                                                l, r,
                                                "Float_LesEq"
                                            ).unwrap().into()
                                        },
                                        Token::GrtEq => {
                                            self.builder.build_float_compare(
                                                FloatPredicate::OGE,
                                                l, r,
                                                "Float_GrtEq"
                                            ).unwrap().into()
                                        },
                                        Token::EqEq => {
                                            self.builder.build_float_compare(
                                                FloatPredicate::OEQ,
                                                    l, r,
                                                "Float_EqEq"
                                            ).unwrap().into()
                                        },
                                        Token::NotEq => {
                                            self.builder.build_float_compare(
                                                FloatPredicate::ONE,
                                                l, r,
                                                "Floar_NEq"
                                            ).unwrap().into()
                                        }
                                        _ => unreachable!()
                                    }
                                },
                                _  => unreachable!()
                            }

                        }
                    }
                }

            }

    }





    pub fn int_type_mapping(&self, ty : &Type) -> inkwell::types::IntType<'ctx>{
        match ty{
            Type::i8 => self.context.i8_type(),
            Type::i16 => self.context.i16_type(),
            Type::i32 =>  self.context.i32_type(),
            Type::i64 =>  self.context.i64_type(),
            Type::i128 => self.context.i128_type(),
            Type::bool => self.context.bool_type(),
            _ => unreachable!()
        }
    }

    fn flt_type_mapping(&self, ty : &Type) -> inkwell::types::FloatType<'ctx>{
        match ty{
            Type::f32 => self.context.f32_type().into(),
            Type::f64 => self.context.f64_type().into(),
            _ => panic!("Expected Type in Float : {:?}", ty),
        }
    }

    fn identifier_type_mapping(&self, ty : &StType) -> BasicTypeEnum<'ctx>{
        match ty{
            StType::BType(ty) => match ty {
                Type::i8 | Type::i16| Type::i32 | Type::i64 | Type::i128 => self.int_type_mapping(ty).into(),
                Type::f32 | Type::f64 => self.flt_type_mapping(ty).into(),
                Type::bool => self.context.bool_type().into(),
                _ => panic!("Expected Type{:?}", ty)
            },
            StType::SType(key) => todo!()
        }
    }

}


    
