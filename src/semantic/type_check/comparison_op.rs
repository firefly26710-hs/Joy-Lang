use crate::parser::tree::data::node::Key;
use crate::semantic::center::sema::Semantic;
use crate::semantic::symbol::data::typ::Type;
use crate::semantic::symbol::st_type::StType;
use crate::semantic::type_check::data::type_state::TypeState;
use crate::semantic::type_check::helper::{is_in_same_set, mem_size};

impl Semantic {
    pub fn check_comparison_op_matches(
        &mut self,
        state_a: &TypeState,
        state_b: &TypeState,
        op_key: Key,
    ) -> TypeState {
        match (state_a, state_b) {
            (TypeState::UndefInt(l_key, l_is_neg), r_typestate) => {
                let l_ty = self.parse_int_type(*l_key, *l_is_neg);
                match r_typestate {
                    TypeState::UndefInt(_, _) => {
                        TypeState::Bool(op_key)
                    },
                    TypeState::UndefFlt(r_key) => {
                        let r_ty = self.parse_flt_type(*r_key);
                        self.error_mismatch_type_between_op_literal(
                            op_key as usize, l_ty.as_st_type(), r_ty.as_st_type()
                        );
                        TypeState::Phi(op_key)
                    },
                    TypeState::Bool(_) => {
                        let r_ty = Type::bool;
                        self.error_mismatch_type_between_op_literal(
                            op_key as usize, l_ty.as_st_type(), r_ty.as_st_type()
                        );
                        TypeState::Phi(op_key)
                    },
                    TypeState::DefType(r_ty) => {
                        if !is_in_same_set(&l_ty, r_ty) {
                            self.error_mismatch_type_between_op_literal(op_key as usize, l_ty.as_st_type(), r_ty.as_st_type());
                            return TypeState::Phi(op_key);
                        }

                        if mem_size(&l_ty) > mem_size(r_ty) {
                            self.error_literal_out_of_range(op_key as usize, &r_ty.as_st_type());
                            return TypeState::Phi(op_key);
                        }

                        TypeState::Bool(op_key)
                    },
                    TypeState::SpcType(key) => {
                        let r_ty = TypeState::SpcType(*key);
                        self.error_mismatch_type_between_op_literal(
                            op_key as usize, l_ty.as_st_type(), r_ty.as_st_type()
                        );
                        TypeState::Phi(op_key)
                    },
                    TypeState::Phi(_) => TypeState::Phi(op_key)
                }
            }
            (TypeState::UndefFlt(l_key), r_typestate) => {
                let l_ty = self.parse_flt_type(*l_key);
                match r_typestate{
                    TypeState::UndefInt(r_key, r_is_neg) => {
                        let r_ty = self.parse_int_type(*r_key, *r_is_neg);
                        self.error_mismatch_type_between_op_literal(
                            op_key as usize, l_ty.as_st_type(), r_ty.as_st_type()
                        );
                        TypeState::Phi(op_key)
                    },
                    TypeState::UndefFlt(_) => {
                        TypeState::Bool(op_key)
                    },
                    TypeState::Bool(_) => {
                        let r_ty = Type::bool;
                        self.error_mismatch_type_between_op_literal(
                            op_key as usize, l_ty.as_st_type(), r_ty.as_st_type()
                        );
                        TypeState::Phi(op_key)
                    },
                    TypeState::DefType(r_ty) => {
                        if !is_in_same_set(&l_ty, r_ty) {
                            self.error_mismatch_type_between_op_literal(op_key as usize, l_ty.as_st_type(), r_ty.as_st_type());
                            return TypeState::Phi(op_key);
                        }

                        if mem_size(&l_ty) > mem_size(r_ty) {
                            self.error_literal_out_of_range(op_key as usize, &r_ty.as_st_type());
                            return TypeState::Phi(op_key);
                        }

                        TypeState::Bool(op_key)
                    },
                    TypeState::SpcType(key) => {
                        let r_ty = TypeState::SpcType(*key);
                        self.error_mismatch_type_between_op_literal(
                            op_key as usize, l_ty.as_st_type(), r_ty.as_st_type()
                        );
                        TypeState::Phi(op_key)
                    },
                    TypeState::Phi(_) => TypeState::Phi(op_key)
                }
            }
            (TypeState::Bool(_), r_typestate) => {
                let l_ty = Type::bool;
                match r_typestate{
                    TypeState::UndefInt(r_key, r_is_neg) => {
                        let r_ty = self.parse_int_type(*r_key, *r_is_neg);
                        self.error_mismatch_type_between_op_literal(
                            op_key as usize, l_ty.as_st_type(), r_ty.as_st_type());
                        TypeState::Phi(op_key)
                    },
                    TypeState::UndefFlt(r_key) => {
                        let r_ty = self.parse_flt_type(*r_key);
                        self.error_mismatch_type_between_op_literal(
                            op_key as usize, l_ty.as_st_type(), r_ty.as_st_type()
                        );
                        TypeState::Phi(op_key)
                    },
                    TypeState::Bool(_) => {
                        TypeState::Bool(op_key)
                    },
                    TypeState::DefType(r_ty) => {
                        if mem_size(&l_ty) == mem_size(r_ty) {
                            self.error_between_literal_op_literal(
                                op_key as usize, l_ty.as_st_type(), r_ty.as_st_type()
                            );
                            return TypeState::Phi(op_key);
                        }

                        self.error_mismatch_type_between_op_literal(
                            op_key as usize, l_ty.as_st_type(), r_ty.as_st_type()
                        );
                        TypeState::Phi(op_key)
                    },
                    TypeState::SpcType(key) => {
                        let r_ty = TypeState::SpcType(*key);
                        self.error_mismatch_type_between_op_literal(
                            op_key as usize, l_ty.as_st_type(), r_ty.as_st_type()
                        );
                        TypeState::Phi(op_key)
                    },
                    TypeState::Phi(_) => TypeState::Phi(op_key)
                }
            }
            (TypeState::DefType(l_ty), r_typestate ) => {
                match r_typestate{
                    TypeState::UndefInt(r_key, r_is_neg) => {
                        let r_ty = &self.parse_int_type(*r_key, *r_is_neg);
                        if !is_in_same_set(l_ty, r_ty) {
                            self.error_mismatch_type_between_op_literal(
                                op_key as usize, l_ty.as_st_type(), r_ty.as_st_type()
                            );
                            TypeState::Phi(op_key);
                        }
                        TypeState::Bool(op_key)
                    },
                    TypeState::UndefFlt(r_key) => {
                        let r_ty = &self.parse_flt_type(*r_key);
                        if !is_in_same_set(l_ty, r_ty) {
                            self.error_mismatch_type_between_op_literal(
                                op_key as usize, l_ty.as_st_type(), r_ty.as_st_type()
                            );
                            return TypeState::Phi(op_key);
                        }
                        TypeState::Bool(op_key)
                    },
                    TypeState::Bool(_) => {
                        let r_ty = &Type::bool;

                        if mem_size(l_ty) == mem_size(r_ty) {
                            self.error_between_literal_op_literal(
                                op_key as usize, l_ty.as_st_type(), r_ty.as_st_type()
                            );
                            return TypeState::Phi(op_key);
                        }

                        self.error_mismatch_type_between_op_literal(
                            op_key as usize, l_ty.as_st_type(), r_ty.as_st_type()
                        );
                        TypeState::Phi(op_key)
                    },
                    TypeState::DefType(r_ty) => {
                        if mem_size(l_ty) == 0 && mem_size(r_ty) == 0 {
                            self.error_between_literal_op_literal(
                                op_key as usize,l_ty.as_st_type() , r_ty.as_st_type()
                            );
                            return TypeState::Phi(op_key);
                        }

                        if mem_size(l_ty) < mem_size(r_ty) {
                            self.error_between_literal_op_literal(
                                op_key as usize,l_ty.as_st_type() , r_ty.as_st_type()
                            );
                            return TypeState::Phi(op_key);
                        }

                        TypeState::Bool(op_key)
                    },
                    TypeState::SpcType(key) => {
                        let r_ty = TypeState::SpcType(*key);
                        self.error_mismatch_type_between_op_literal(
                            op_key as usize, l_ty.as_st_type(), r_ty.as_st_type()
                        );
                        TypeState::Phi(op_key)
                    },
                    TypeState::Phi(_) => TypeState::Phi(op_key)
                }
            },
            (TypeState::SpcType(l_key), r_typestate) => {
                todo!()
            },
            (TypeState::Phi(_), _) => TypeState::Phi(op_key),
        }
    }
}
