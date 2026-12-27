use crate::parser::tree::data::node::Key;
use crate::semantic::center::sema::Semantic;
use crate::semantic::symbol::data::typ::Type;
use crate::semantic::symbol::st_type::StType;
use crate::semantic::type_check::data::type_state::TypeState;
use crate::semantic::type_check::helper::{is_in_same_set, mem_size};

impl Semantic {
    pub fn check_regular_op_matches(
        &mut self,
        state_a: &TypeState,
        state_b: &TypeState,
        op_key: Key,
        lhs: usize,
        rhs: usize,
    ) -> TypeState {
        match (state_a, state_b) {
            (TypeState::UndefInt(l_key, l_is_neg), r_typestate) => {
                let l_ty = &self.parse_int_type(*l_key, *l_is_neg);
                match r_typestate {
                    TypeState::UndefInt(r_key, r_is_neg) => {
                        let r_ty = self.parse_int_type(*r_key, *r_is_neg);
                        if mem_size(&l_ty) >= mem_size(&r_ty) {
                            TypeState::UndefInt(*l_key, *l_is_neg)
                        } else {
                            TypeState::UndefInt(*r_key, *r_is_neg)
                        }
                    }
                    TypeState::UndefFlt(r_key) => {
                        let r_ty = self.parse_flt_type(*r_key);
                        self.error_literal_combine(
                            op_key as usize,
                            l_ty.as_st_type(),
                            r_ty.as_st_type(),
                        );
                        TypeState::Phi(op_key)
                    }
                    TypeState::Bool(_) => {
                        let r_ty = Type::bool;
                        self.error_literal_combine(
                            op_key as usize,
                            l_ty.as_st_type(),
                            r_ty.as_st_type(),
                        );
                        TypeState::Phi(op_key)
                    }
                    TypeState::DefType(ty) => {
                        let r_ty = ty;
                        if !is_in_same_set(l_ty, r_ty) {
                            self.error_mismatch_expression_type(
                                lhs,
                                &l_ty.as_st_type(),
                                &r_ty.as_st_type(),
                            );
                            return TypeState::DefType(ty.clone());
                        }

                        if mem_size(l_ty) > mem_size(r_ty) {
                            self.error_literal_out_of_range(lhs, &StType::BType(*r_ty))
                        }

                        TypeState::DefType(ty.clone())
                    }
                    TypeState::SpcType(key) => {
                        let r_ty = TypeState::SpcType(*key);
                        self.error_literal_combine(
                            op_key as usize,
                            l_ty.as_st_type(),
                            r_ty.as_st_type(),
                        );

                        TypeState::Phi(op_key)
                    }
                    TypeState::Phi(_) => TypeState::Phi(op_key),
                }
            }
            (TypeState::UndefFlt(l_key), r_typestate) => {
                let l_ty = &self.parse_flt_type(*l_key);
                match r_typestate {
                    TypeState::UndefInt(r_key, r_is_neg) => {
                        let r_ty = self.parse_int_type(*r_key, *r_is_neg);
                        self.error_literal_combine(
                            op_key as usize,
                            l_ty.as_st_type(),
                            r_ty.as_st_type(),
                        );
                        TypeState::Phi(op_key)
                    }
                    TypeState::UndefFlt(r_key) => {
                        let r_ty = self.parse_flt_type(*r_key);
                        if mem_size(&l_ty) >= (mem_size(&r_ty)) {
                            TypeState::UndefFlt(*l_key)
                        } else {
                            TypeState::UndefFlt(*r_key)
                        }
                    }
                    TypeState::Bool(_) => {
                        let r_ty = Type::bool;
                        self.error_literal_combine(
                            op_key as usize,
                            l_ty.as_st_type(),
                            r_ty.as_st_type(),
                        );
                        TypeState::Phi(op_key)
                    }
                    TypeState::DefType(ty) => {
                        let r_ty = ty;
                        if !is_in_same_set(l_ty, r_ty) {
                            self.error_mismatch_expression_type(
                                lhs,
                                &l_ty.as_st_type(),
                                &r_ty.as_st_type(),
                            );
                            return TypeState::DefType(ty.clone());
                        }

                        if mem_size(&l_ty) > mem_size(r_ty) {
                            self.error_literal_out_of_range(lhs, &StType::BType(*r_ty))
                        }

                        TypeState::DefType(ty.clone())
                    }
                    TypeState::SpcType(key) => {
                        let r_ty = TypeState::SpcType(*key);
                        self.error_literal_combine(
                            op_key as usize,
                            l_ty.as_st_type(),
                            r_ty.as_st_type(),
                        );

                        TypeState::Phi(op_key)
                    }
                    TypeState::Phi(_) => TypeState::Phi(op_key),
                }
            }
            (TypeState::Bool(_), r_typestate) => {
                let l_ty = Type::bool;
                match r_typestate {
                    TypeState::UndefInt(r_key, r_is_neg) => {
                        let r_ty = self.parse_int_type(*r_key, *r_is_neg);
                        self.error_literal_combine(
                            op_key as usize,
                            r_ty.as_st_type(),
                            l_ty.as_st_type(),
                        );
                        TypeState::Phi(op_key)
                    }
                    TypeState::UndefFlt(r_key) => {
                        let r_ty = self.parse_flt_type(*r_key);
                        self.error_literal_combine(
                            op_key as usize,
                            l_ty.as_st_type(),
                            r_ty.as_st_type(),
                        );
                        TypeState::Phi(op_key)
                    }
                    TypeState::Bool(_) => {
                        self.error_literal_combine(
                            op_key as usize,
                            Type::bool.as_st_type(),
                            Type::bool.as_st_type(),
                        );
                        TypeState::Phi(op_key)
                    }
                    TypeState::DefType(ty) => {
                        let r_ty = ty;
                        if is_in_same_set(&l_ty, r_ty) {
                            self.error_literal_combine(
                                op_key as usize,
                                r_ty.as_st_type(),
                                l_ty.as_st_type(),
                            );
                            return TypeState::DefType(ty.clone());
                        }
                        self.error_mismatch_expression_type(
                            lhs,
                            &r_ty.as_st_type(),
                            &l_ty.as_st_type(),
                        );
                        TypeState::DefType(ty.clone())
                    }
                    TypeState::SpcType(key) => {
                        let r_ty = TypeState::SpcType(*key);
                        self.error_literal_combine(
                            op_key as usize,
                            l_ty.as_st_type(),
                            r_ty.as_st_type(),
                        );

                        TypeState::Phi(op_key)
                    }
                    TypeState::Phi(_) => TypeState::Phi(op_key),
                }
            }
            (TypeState::DefType(ty), r_typestate) => {
                let l_ty = ty;
                match r_typestate {
                    TypeState::UndefInt(r_key, r_is_neg) => {
                        let r_ty = &self.parse_int_type(*r_key, *r_is_neg);
                        if !is_in_same_set(l_ty, r_ty) {
                            self.error_literal_combine(
                                op_key as usize,
                                r_ty.as_st_type(),
                                l_ty.as_st_type(),
                            );
                            return TypeState::DefType(l_ty.clone());
                        }

                        if mem_size(l_ty) < mem_size(r_ty) {
                            self.error_literal_out_of_range(rhs, &StType::BType(*r_ty))
                        }

                        TypeState::DefType(l_ty.clone())
                    }
                    TypeState::UndefFlt(r_key) => {
                        let r_ty = &self.parse_flt_type(*r_key);
                        if !is_in_same_set(l_ty, r_ty) {
                            self.error_mismatch_expression_type(
                                rhs,
                                &l_ty.as_st_type(),
                                &r_ty.as_st_type(),
                            );
                            return TypeState::DefType(l_ty.clone());
                        }

                        if mem_size(l_ty) < mem_size(r_ty) {
                            self.error_literal_out_of_range(rhs, &StType::BType(*r_ty))
                        }

                        TypeState::DefType(l_ty.clone())
                    }
                    TypeState::Bool(_) => {
                        let r_ty = &Type::bool;
                        if is_in_same_set(l_ty, r_ty) {
                            self.error_literal_combine(
                                op_key as usize,
                                l_ty.as_st_type(),
                                r_ty.as_st_type(),
                            );
                            return TypeState::DefType(l_ty.clone());
                        }

                        self.error_mismatch_expression_type(
                            rhs,
                            &l_ty.as_st_type(),
                            &r_ty.as_st_type(),
                        );
                        TypeState::DefType(l_ty.clone())
                    }
                    TypeState::DefType(r_ty) => {
                        if !is_in_same_set(l_ty, r_ty) {
                            self.error_literal_combine(
                                op_key as usize,
                                l_ty.as_st_type(),
                                r_ty.as_st_type(),
                            );
                            return TypeState::DefType(l_ty.clone());
                        }

                        if mem_size(l_ty) < mem_size(r_ty) {
                            self.error_literal_out_of_range(rhs, &l_ty.as_st_type());
                        }

                        TypeState::DefType(l_ty.clone())
                    }
                    TypeState::SpcType(key) => {
                        let r_ty = TypeState::SpcType(*key);
                        self.error_literal_combine(
                            op_key as usize,
                            l_ty.as_st_type(),
                            r_ty.as_st_type(),
                        );

                        TypeState::Phi(op_key)
                    }
                    TypeState::Phi(_) => TypeState::Phi(op_key),
                }
            }
            (TypeState::SpcType(l_key), r_typestate) => {
                let l_ty = TypeState::SpcType(*l_key);
                match r_typestate {
                    TypeState::UndefInt(r_key, r_is_neg) => {
                        let r_ty = &self.parse_int_type(*r_key, *r_is_neg);
                        self.error_literal_combine(
                            op_key as usize,
                            r_ty.as_st_type(),
                            l_ty.as_st_type(),
                        );

                        TypeState::Phi(op_key)
                    }
                    TypeState::UndefFlt(r_key) => {
                        let r_ty = &self.parse_flt_type(*r_key);
                        self.error_literal_combine(
                            op_key as usize,
                            r_ty.as_st_type(),
                            l_ty.as_st_type(),
                        );

                        TypeState::Phi(op_key)
                    }
                    TypeState::Bool(_) => {
                        let r_ty = &Type::bool;
                        self.error_literal_combine(
                            op_key as usize,
                            r_ty.as_st_type(),
                            l_ty.as_st_type(),
                        );

                        TypeState::Phi(op_key)
                    }
                    TypeState::DefType(r_ty) => {
                        self.error_literal_combine(
                            op_key as usize,
                            r_ty.as_st_type(),
                            l_ty.as_st_type(),
                        );

                        TypeState::DefType(*r_ty)
                    }
                    TypeState::SpcType(r_key) => {
                        let r_ty = TypeState::SpcType(*r_key);
                        self.error_literal_combine(
                            op_key as usize,
                            l_ty.as_st_type(),
                            r_ty.as_st_type(),
                        );
                        TypeState::Phi(op_key)
                    }
                    TypeState::Phi(_) => TypeState::Phi(op_key),
                }
            }
            (TypeState::Phi(_), _) => TypeState::Phi(op_key),
        }
    }
}
