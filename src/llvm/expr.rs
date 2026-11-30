use crate::llvm::codegen::Codegen;
use inkwell::types::BasicTypeEnum;
use inkwell::values::BasicValueEnum;
use inkwell::{FloatPredicate, IntPredicate};
use crate::lexer::tokenizer::source::token::Token;
use crate::parser::tree::data::ast::NONE;
use crate::semantic::symbol::data::ty::Type;

impl<'ctx>Codegen<'ctx>{
    pub fn build_expr(&mut self, expr_idx : usize, depth : u8) -> BasicValueEnum<'ctx>{
        let tok = self.semantic.nodes[expr_idx].token.clone();
        let key = self.semantic.nodes[expr_idx].key;
        let (start, end) = self.semantic.nodes[expr_idx].u32_get();

        if matches!(tok, Token::CallKw){
            todo!()
           //return self.build_expr_call(start, end)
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

                    let alloc = self.get_var_ptr(key);
                    let var_type = &self.get_var_type(key, depth);
                    let basic_ty: BasicTypeEnum<'ctx> = self.identifier_type_mapping(var_type);
                    let name_str = &self.semantic.input[a_start ..a_end];
                    self.builder.build_load(basic_ty, alloc, name_str).unwrap()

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
                            let rhs = self.build_expr(r_idx as usize, depth);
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


                            let lhs = self.build_expr(lhs_idx, depth);
                            let rhs = self.build_expr(rhs_idx, depth);
                            match(lhs, rhs){

                                (BasicValueEnum::IntValue(l), BasicValueEnum::IntValue(r)) => match tok{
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
                                },
                                (BasicValueEnum::FloatValue(l), BasicValueEnum::FloatValue(r)) => match tok{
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
                                },
                                _  => unreachable!()
                            }

                        }
                    }
                }

            }

    }

    // fn build_expr_call(&mut self ,start : u32, end : u32) -> BasicValueEnum<'ctx>{
    //     let name_idx = self.get_edge_slice(start, end)[0];
    //     let name_key = self.get_node(name_idx).key;
    //     let has_param = self.get_edge_slice(start, end).len() > 1;
    //     let len = self.get_edge_slice(start, end).len() - 1;
    //
    //
    //     if has_param{
    //         let params_idxs = &self.parser.look_param_interval(name_key);
    //         let param_start = params_idxs.start as usize;
    //         let param_end = params_idxs.end as usize;
    //
    //         for i in 0..len{
    //             let ty = &self.semantic.var_types[param_start..=param_end][i].clone();
    //             let expr_idx = self.semantic.edges[(start as usize) + 1 + i] as usize;
    //             let val = if ty != &Type::bool {
    //                 self.build_expr(expr_idx, &ty)
    //             } else {
    //                 self.build_expr(expr_idx, &Type::i64)
    //             };
    //
    //             self.call_param_types.push(val.into());
    //         }
    //     }
    //
    //     let func = self.get_func_ptr(name_key);
    //     let str_interval = &self.semantic.intervals[name_key as usize];
    //     let str_s = str_interval.start as usize;
    //     let str_e = str_interval.end as usize;
    //     let name_str = &self.semantic.input[str_s..str_e];
    //     let func_call_val = self.builder.build_call(func, &self.call_param_types, format!("function {name_str}").as_str()).unwrap();
    //     self.call_param_types.clear();
    //     func_call_val.try_as_basic_value().unwrap_basic()
    // }



    pub fn int_type_mapping(&self, ty : &Type)  -> inkwell::types::IntType<'ctx>{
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

    fn identifier_type_mapping(&self, ty : &Type) -> BasicTypeEnum<'ctx>{
        match ty{
            Type::i8 |Type::i16|Type::i32 | Type::i64 | Type::i128 => self.int_type_mapping(ty).into(),
            Type::f32 | Type::f64 => self.flt_type_mapping(ty).into(),
            Type::bool => self.context.bool_type().into(),
            _ => panic!("Expected Type{:?}", ty)
        }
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
    
