use crate::parser::tree::data::node::Key;
use crate::semantic::center::sema::Semantic;
use crate::semantic::symbol::data::typ::Type;
use crate::semantic::symbol::StType::StType;
use crate::semantic::type_check::data::type_state::TypeState;
use crate::semantic::type_check::helper::{is_in_same_set, mem_size};

impl Semantic {
    pub fn check_regular_op_matches(
        &mut self,
        state_a: &TypeState,
        state_b: &TypeState,
        op_key: Key
    ) -> TypeState {
        match (state_a, state_b) {
            (TypeState::UndefInt(l_key, l_is_neg), TypeState::UndefInt(r_key, r_is_neg)) => {
                let l_type = &self.parse_int_type(*l_key, *l_is_neg);
                let r_type =  &self.parse_int_type(*r_key, *r_is_neg);

                if mem_size(&l_type) >= (mem_size(&r_type)) {
                    TypeState::UndefInt(*l_key, *l_is_neg)
                } else {
                    TypeState::UndefInt(*r_key, *r_is_neg)
                }
            },
            (TypeState::UndefInt(_, _), TypeState::UndefFlt(_)) => {
                self.error_mismatch_between_two_type_state(op_key, &state_a, &state_b);
                TypeState::Phi(op_key)
            },
            (TypeState::UndefInt(_, _), TypeState::Bool(_)) => {
                self.error_mismatch_between_two_type_state(op_key, &state_a, &state_b);
                TypeState::Phi(op_key)
            },
            (TypeState::UndefInt(l_key, is_neg), TypeState::DefType(ty)) => {
                let l_ty = &self.parse_int_type(*l_key, *is_neg);
                let r_ty = ty;

                if !is_in_same_set(l_ty, r_ty) {
                    self.error_mismatch_type_between_literal_literal(*l_key, l_ty, r_ty);
                    return TypeState::Phi(op_key);
                }

                if mem_size(l_ty) > mem_size(r_ty) {
                    self.error_literal_out_of_range(op_key, &StType::BType(*r_ty))
                }

                TypeState::DefType(ty.clone())
            },
            (TypeState::UndefInt(_, _), TypeState::Phi(key)) => {
                TypeState::Phi(*key)
            },
            (TypeState::UndefInt(_, _), TypeState::SpcType(key)) => {
                todo!()
            },
            (TypeState::UndefFlt(l_key), TypeState::UndefFlt(r_key)) => {
                let l_type = self.parse_flt_type(*l_key);
                let r_type = self.parse_flt_type(*r_key);

                if mem_size(&l_type) >= (mem_size(&r_type)) {
                    TypeState::UndefFlt(*l_key)
                } else {
                    TypeState::UndefFlt(*r_key)
                }
            },
            (TypeState::UndefFlt(_), TypeState::UndefInt(_, _)) => {
                self.error_mismatch_between_two_type_state(op_key, state_a, state_b);
                TypeState::Phi(op_key)
            },
            (TypeState::UndefFlt(_), TypeState::Bool(_)) => {
                self.error_mismatch_between_two_type_state(op_key, state_a, state_a);
                TypeState::Phi(op_key)
            },
            (TypeState::UndefFlt(l_key), TypeState::DefType(ty)) => {
                let l_ty = &self.parse_flt_type(*l_key);
                let r_ty = ty;

                if !is_in_same_set(l_ty, r_ty) {
                    self.error_mismatch_type_between_literal_literal(*l_key, r_ty, l_ty);
                    return TypeState::Phi(op_key);
                }

                if mem_size(l_ty) > mem_size(r_ty) {
                    self.error_literal_out_of_range(op_key, &StType::BType(*r_ty));
                    return TypeState::Phi(op_key);
                }

                TypeState::DefType(l_ty.clone())
            },
            (TypeState::UndefFlt(_), TypeState::Phi(key)) => {
                TypeState::Phi(*key)
            },
            (TypeState::UndefFlt(_), TypeState::SpcType(_)) => {
                todo!()
            }

            (TypeState::Bool(_), TypeState::UndefInt(_, _)) => {
                self.error_mismatch_between_two_type_state(op_key, state_a, state_a);
                TypeState::Phi(op_key)
            },
            (TypeState::Bool(_), TypeState::UndefFlt(_)) => {
                self.error_mismatch_between_two_type_state(op_key, state_a, state_a);
                TypeState::Phi(op_key)
            }
            (TypeState::Bool(_), TypeState::Bool(_)) => {
                self.error_between_illegal_op_using(op_key, Type::bool, Type::bool);
                TypeState::Phi(op_key)
            }
            (TypeState::Bool(_), TypeState::DefType(ty)) => {
                let l_ty = &Type::bool;
                let r_ty = ty;
                if is_in_same_set(l_ty, r_ty){
                    self.error_between_illegal_op_using(op_key, l_ty.clone(), r_ty.clone());
                    return TypeState::Phi(op_key);
                }

                self.error_mismatch_between_two_type_state(op_key, state_a, state_a);
                TypeState::Phi(op_key)
            },
            (TypeState::Bool(_),TypeState::Phi(key)) => {
                TypeState::Phi(*key)
            },
            (TypeState::Bool(_), TypeState::SpcType(_)) => {
                todo!()
            }
            (TypeState::DefType(l_ty), TypeState::DefType(r_ty)) => {
                if !is_in_same_set(l_ty, r_ty) {
                    self.error_mismatch_type_between_literal_literal(op_key, l_ty, r_ty);
                    return TypeState::Phi(op_key);
                }

                if mem_size(l_ty) < mem_size(r_ty) {
                    panic!("Mismatch Type {:?} ", l_ty)
                }

                TypeState::DefType(l_ty.clone())
            },
            (TypeState::DefType(ty), TypeState::UndefInt(r_key, is_neg)) => {

                let l_ty = ty;
               
                let r_ty = &self.parse_int_type(*r_key, *is_neg);
                if !is_in_same_set(l_ty, r_ty) {
                    self.error_mismatch_between_two_type_state(op_key, state_a, state_a);
                    return TypeState::Phi(op_key);
                }

                if mem_size(l_ty) < mem_size(r_ty) {
                    panic!("literal out of range {:?} ", l_ty)
                }
                TypeState::DefType(l_ty.clone())
            }
            (TypeState::DefType(ty), TypeState::UndefFlt(r_key)) => {
                let l_ty = ty;
                let r_ty = &self.parse_flt_type(*r_key);
                if !is_in_same_set(l_ty, r_ty) {
                    self.error_mismatch_type_between_literal_literal(op_key, l_ty, r_ty);
                    return TypeState::Phi(op_key)
                }

                if mem_size(l_ty) < mem_size(r_ty) {
                    panic!("literal out of range {:?} ", l_ty);
                }

                TypeState::DefType(l_ty.clone())
            },
            (TypeState::DefType(l_ty), TypeState::Bool(_)) => {
                let r_ty = &Type::bool;
                if is_in_same_set(l_ty, r_ty) {
                    self.error_between_illegal_op_using(op_key, l_ty.clone(), r_ty.clone());
                    return TypeState::Phi(op_key);
                }

                self.error_mismatch_between_two_type_state(op_key, state_a, state_a);
                TypeState::Phi(op_key)
            },
            (TypeState::DefType(_), TypeState::SpcType(_)) => {
                todo!()
            },
            (TypeState::DefType(_), TypeState::Phi(key)) => {
                TypeState::Phi(*key)
            }
            (TypeState::Phi(key),TypeState::UndefInt(_, _)) => {
                TypeState::Phi(*key)
            },
            (TypeState::Phi(key),TypeState::UndefFlt(_)) => {
                TypeState::Phi(*key)
            },
            (TypeState::Phi(key),TypeState::Bool(_)) => {
                TypeState::Phi(*key)
            },
            (TypeState::Phi(key), TypeState::DefType(_)) => {
                TypeState::Phi(*key)
            },
            (TypeState::Phi(key),TypeState::Phi(_)) => {
                TypeState::Phi(*key)
            },
            (TypeState::Phi(_), TypeState::SpcType(_)) => {
                todo!()
            },
            (TypeState::SpcType(_), TypeState::Phi(_)) => {
                todo!()
            },
            (TypeState::SpcType(_), other_type_state) => {
                todo!()
            }

        }
    }
}
