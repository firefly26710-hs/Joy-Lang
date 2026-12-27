use crate::lexer::tokenizer::source::token::Token;
use crate::parser::tree::data::ast::{NONE, NodeIdx};
use crate::semantic::center::sema::Semantic;
use crate::semantic::symbol::data::typ::Type;
use crate::semantic::symbol::st_type::StType;
use crate::semantic::type_check::data::type_state::TypeState;
use crate::semantic::type_check::helper::{is_in_same_set, mem_size};

impl Semantic {
    pub fn type_check(
        &mut self,
        declared_type: &StType,
        expr_idx: NodeIdx,
        depth: u8,
    ) -> TypeState {
        if expr_idx == NONE {
            return TypeState::Phi(NONE);
        }
        let expr_type_state = &self.get_expr_type_state(expr_idx, declared_type, false, depth);
        if matches!(declared_type, StType::BType(Type::void)) {
            return match expr_type_state {
                TypeState::UndefInt(key, is_neg) => {
                    let expr_type = &self.parse_int_type(*key, *is_neg);
                    match expr_type {
                        Type::i8 | Type::i16 | Type::i32 => {}
                        Type::i64 | Type::i128 => self
                            .error_expr_out_of_range(expr_idx as usize, StType::BType(Type::f32)),
                        _ => unreachable!(),
                    }
                    TypeState::DefType(Type::i32)
                }
                _ => *expr_type_state,
            };
        }

        match declared_type {
            StType::BType(dec_ty) => match expr_type_state {
                TypeState::UndefInt(key, is_neg) => {
                    let expr_type = &self.parse_int_type(*key, *is_neg);
                    if !is_in_same_set(dec_ty, expr_type) {
                        let st_expr_type = StType::BType(*expr_type);
                        self.error_mismatch_expression_type(
                            expr_idx as usize,
                            declared_type,
                            &st_expr_type,
                        );
                        return TypeState::DefType(*dec_ty);
                    }

                    if mem_size(dec_ty) < mem_size(expr_type) {
                        self.error_expr_out_of_range(expr_idx as usize, *declared_type)
                    }

                    TypeState::DefType(*dec_ty)
                }
                TypeState::UndefFlt(key) => {
                    let expr_type = &self.parse_flt_type(*key);
                    if !is_in_same_set(dec_ty, expr_type) {
                        let st_expr_type = StType::BType(*expr_type);
                        self.error_mismatch_expression_type(
                            expr_idx as usize,
                            declared_type,
                            &st_expr_type,
                        );
                        return TypeState::DefType(*dec_ty);
                    }
                    if mem_size(dec_ty) < mem_size(expr_type) {
                        self.error_expr_out_of_range(expr_idx as usize, *declared_type)
                    }

                    TypeState::DefType(*dec_ty)
                }
                TypeState::Bool(_) => {
                    let expr_type = &Type::bool;
                    if !is_in_same_set(dec_ty, expr_type) {
                        let st_expr_type = StType::BType(*expr_type);
                        self.error_mismatch_expression_type(
                            expr_idx as usize,
                            declared_type,
                            &st_expr_type,
                        );
                        return TypeState::DefType(*dec_ty);
                    }
                    if mem_size(dec_ty) < mem_size(expr_type) {
                        self.error_expr_out_of_range(expr_idx as usize, *declared_type)
                    }

                    TypeState::DefType(*dec_ty)
                }
                TypeState::DefType(expr_type) => {
                    if !is_in_same_set(dec_ty, &expr_type) {
                        let st_expr_type = StType::BType(*expr_type);
                        self.error_mismatch_expression_type(
                            expr_idx as usize,
                            declared_type,
                            &st_expr_type,
                        );
                        return TypeState::DefType(*dec_ty);
                    }

                    if mem_size(dec_ty) < mem_size(&expr_type) {
                        self.error_expression_out_of_range(expr_idx as usize, &dec_ty.as_st_type());
                    }

                    if mem_size(dec_ty) < mem_size(expr_type) {
                        self.error_expr_out_of_range(expr_idx as usize, *declared_type)
                    }
                    TypeState::DefType(*dec_ty)
                }
                TypeState::SpcType(key) => {
                    let st_expr_type = StType::SType(*key);
                    self.error_mismatch_expression_type(
                        expr_idx as usize,
                        declared_type,
                        &st_expr_type,
                    );
                    TypeState::Phi(*key)
                }
                TypeState::Phi(key) => TypeState::Phi(*key),
            },
            StType::SType(key) => match expr_type_state {
                TypeState::UndefInt(key, is_neg) => {
                    self.error_mismatch_expression_type(
                        expr_idx as usize,
                        declared_type,
                        &expr_type_state.as_st_type(),
                    );
                    declared_type.as_type_state()
                }
                TypeState::UndefFlt(key) => {
                    self.error_mismatch_expression_type(
                        expr_idx as usize,
                        declared_type,
                        &expr_type_state.as_st_type(),
                    );
                    declared_type.as_type_state()
                }
                TypeState::Bool(_) => {
                    self.error_mismatch_expression_type(
                        expr_idx as usize,
                        declared_type,
                        &expr_type_state.as_st_type(),
                    );
                    declared_type.as_type_state()
                }
                TypeState::DefType(expr_type) => {
                    self.error_mismatch_expression_type(
                        expr_idx as usize,
                        declared_type,
                        &expr_type_state.as_st_type(),
                    );
                    TypeState::Phi(*key)
                }
                TypeState::SpcType(key) => {
                    if !self.matches_str(*key, *key) {
                        self.error_mismatch_expression_type(
                            expr_idx as usize,
                            declared_type,
                            &expr_type_state.as_st_type(),
                        );
                        return TypeState::Phi(*key);
                    }

                    TypeState::SpcType(*key)
                }
                TypeState::Phi(key) => TypeState::Phi(*key),
            },
        }
    }
    fn get_expr_type_state(
        &mut self,
        expr_idx: NodeIdx,
        declared_type: &StType,
        is_reg_op: bool,
        var_depth: u8,
    ) -> TypeState {
        if expr_idx == NONE {
            return TypeState::Phi(NONE);
        }
        let node = &self.nodes[expr_idx as usize];
        let tok = &node.token;
        let key = node.key;
        let (left_span, right_span) = node.u32_get();
        if matches!(tok, Token::FnCallKw) {
            return self.analyze_fn_call(expr_idx as usize, var_depth);
        }

        if matches!(tok, Token::StructCallKw) {
            return self.analyze_struct_call(expr_idx as usize, var_depth);
        }

        match (left_span, right_span) {
            (NONE, NONE) => match tok {
                Token::Int => {
                    let int_type = self.parse_int_type(key, false);
                    if is_reg_op && mem_size(&int_type) > 3 {
                        self.error_literal_out_of_range(expr_idx as usize, &Type::i32.as_st_type());
                    }
                    TypeState::UndefInt(key, false)
                }
                Token::Float => TypeState::UndefFlt(key),
                Token::True | Token::False => TypeState::Bool(key),
                Token::Ident => self.look_up_var_type_state(key, var_depth),
                _ => unreachable!(),
            },
            (l_span, r_span) => {
                let l_idx = self.edges[l_span as usize..=r_span as usize][0];
                let r_idx = self.edges[l_span as usize..=r_span as usize][1];

                match (l_idx, r_idx) {
                    (NONE, r_idx) => match tok {
                        Token::Sub => {
                            let r_state = self.get_expr_type_state(
                                r_idx,
                                declared_type,
                                is_reg_op,
                                var_depth,
                            );
                            match r_state {
                                TypeState::UndefInt(val_key, is_reg) => match is_reg {
                                    true => TypeState::UndefInt(val_key, false),
                                    false => TypeState::UndefInt(val_key, true),
                                },
                                TypeState::UndefFlt(val_key) => TypeState::UndefFlt(val_key),
                                TypeState::Bool(_) => {
                                    self.error_unary_mismatch_type(
                                        key as usize,
                                        r_idx as usize,
                                        Type::bool.as_st_type(),
                                    );
                                    TypeState::Phi(key)
                                }
                                TypeState::DefType(ty) => {
                                    if mem_size(&ty) == 0 {
                                        self.error_unary_mismatch_type(
                                            key as usize,
                                            r_idx as usize,
                                            Type::bool.as_st_type(),
                                        );
                                    }

                                    TypeState::DefType(ty)
                                }
                                TypeState::Phi(_) => TypeState::Phi(key),
                                TypeState::SpcType(_) => {
                                    todo!()
                                }
                            }
                        }
                        Token::LogicNot => {
                            let r_state = self.get_expr_type_state(
                                r_idx,
                                declared_type,
                                is_reg_op,
                                var_depth,
                            );
                            match r_state {
                                TypeState::UndefInt(val_key, is_reg) => {
                                    let int_type = self.parse_int_type(val_key, is_reg);
                                    self.error_unary_mismatch_type(
                                        key as usize,
                                        r_idx as usize,
                                        int_type.as_st_type(),
                                    );
                                    TypeState::Phi(key)
                                }
                                TypeState::UndefFlt(val_key) => {
                                    let flt_type = self.parse_flt_type(val_key);
                                    self.error_unary_mismatch_type(
                                        key as usize,
                                        r_idx as usize,
                                        flt_type.as_st_type(),
                                    );
                                    TypeState::Phi(key)
                                }
                                TypeState::Bool(_) => TypeState::Bool(key),
                                TypeState::DefType(ty) => {
                                    if mem_size(&ty) > 0 {
                                        self.error_unary_mismatch_type(
                                            key as usize,
                                            r_idx as usize,
                                            ty.as_st_type(),
                                        );
                                        return TypeState::Phi(key);
                                    }

                                    TypeState::Bool(key)
                                }
                                TypeState::Phi(_) => TypeState::Phi(key),
                                TypeState::SpcType(_) => {
                                    todo!()
                                }
                            }
                        }
                        _ => unreachable!(),
                    },
                    (l_idx, r_idx) => match tok {
                        Token::Add | Token::Sub | Token::Mul | Token::Div => {
                            let l_state =
                                self.get_expr_type_state(l_idx, declared_type, true, var_depth);
                            let r_state =
                                self.get_expr_type_state(r_idx, declared_type, true, var_depth);
                            self.check_regular_op_matches(
                                &l_state,
                                &r_state,
                                key,
                                l_idx as usize,
                                r_idx as usize,
                            )
                        }
                        Token::Grt
                        | Token::GrtEq
                        | Token::Les
                        | Token::LesEq
                        | Token::EqEq
                        | Token::NotEq => {
                            let l_state =
                                self.get_expr_type_state(l_idx, declared_type, false, var_depth);
                            let r_state =
                                self.get_expr_type_state(r_idx, declared_type, false, var_depth);
                            self.check_comparison_op_matches(
                                &l_state,
                                &r_state,
                                key,
                                l_idx as usize,
                                r_idx as usize,
                            )
                        }
                        Token::LogicAnd | Token::LogicOr => {
                            let l_state =
                                self.get_expr_type_state(l_idx, declared_type, false, var_depth);
                            let r_state =
                                self.get_expr_type_state(r_idx, declared_type, false, var_depth);

                            self.check_binary_op_matches(&l_state, &r_state, key)
                        }
                        Token::Dot => {
                            let l_state =
                                self.get_expr_type_state(l_idx, declared_type, false, var_depth);
                            let spc_key = match l_state {
                                TypeState::SpcType(key) => key,
                                TypeState::Phi(key) => return TypeState::Phi(key),
                                _ => {
                                    dbg!(l_state);
                                    unreachable!()
                                }
                            };
                            let r_tok = &self.nodes[r_idx as usize].token;
                            match r_tok {
                                Token::Ident => {
                                    let key = self.nodes[r_idx as usize].key;
                                    self.look_up_member_type(spc_key, key)
                                }
                                Token::FnCallKw => {
                                    self.look_up_struct_fn_type(spc_key, r_idx, var_depth)
                                }
                                _ => todo!(),
                            }
                        }
                        _ => unreachable!(),
                    },
                }
            }
        }
    }
}
