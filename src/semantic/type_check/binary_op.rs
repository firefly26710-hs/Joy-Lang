use crate::parser::tree::data::node::Key;
use crate::semantic::center::sema::Semantic;
use crate::semantic::symbol::data::btype::BType;
use crate::semantic::type_check::data::type_state::TypeState;
use crate::semantic::type_check::helper::{is_in_same_set, weight};

impl Semantic {
    pub fn check_binary_op_matches(
        &mut self,
        state_a: &TypeState,
        state_b: &TypeState,
        op_key: Key,
    ) -> TypeState {
        match (state_a, state_b) {
            (TypeState::Integer(l_key, l_is_neg), TypeState::Integer(_, r_is_neg)) => {
                let l_type = self.parse_int_type(*l_key, *l_is_neg);
                let r_type = self.parse_int_type(*l_key, *r_is_neg);
                self.error_between_op_literal_literal(op_key, l_type, r_type);
                TypeState::Phi(op_key)
            }
            (TypeState::Integer(l_key, is_neg), TypeState::Float(r_key)) => {
                let l_type = self.parse_int_type(*l_key, *is_neg);
                let r_type = self.parse_flt_type(*r_key);
                self.error_between_op_literal_literal(op_key, l_type, r_type);
                TypeState::Phi(op_key)
            }
            (TypeState::Integer(l_key, is_neg), TypeState::Bool(_)) => {
                let l_type = self.parse_int_type(*l_key, *is_neg);
                let r_type = BType::bool;
                self.error_mismatch_type_between_literal_literal(*l_key, &l_type, &r_type);
                TypeState::Phi(op_key)
            }
            (TypeState::Integer(l_key, is_neg), TypeState::Stable(ty)) => {
                let l_ty = &self.parse_int_type(*l_key, *is_neg);
                let r_ty = ty;
                if !is_in_same_set(l_ty, r_ty) {
                    self.error_mismatch_type_between_literal_literal(op_key, &r_ty, &l_ty);
                    return TypeState::Phi(op_key);
                }

                TypeState::Bool(op_key)
            }
            (TypeState::Integer(_, _), TypeState::Phi(key)) => TypeState::Phi(*key),
            (TypeState::Float(l_key), TypeState::Float(r_key)) => {
                let l_ty = self.parse_flt_type(*l_key);
                let r_ty = self.parse_flt_type(*r_key);
                self.error_between_op_literal_literal(op_key, l_ty, r_ty);
                TypeState::Phi(op_key)
            }
            (TypeState::Float(l_key), TypeState::Integer(r_key, is_neg)) => {
                let l_type = self.parse_flt_type(*l_key);
                let r_type = self.parse_int_type(*r_key, *is_neg);
                self.error_between_op_literal_literal(op_key, l_type, r_type);
                TypeState::Phi(op_key)
            }
            (TypeState::Float(l_key), TypeState::Bool(_)) => {
                let l_type = self.parse_flt_type(*l_key);
                let r_type = BType::bool;
                self.error_mismatch_type_between_literal_literal(*l_key, &l_type, &r_type);
                TypeState::Phi(op_key)
            }
            (TypeState::Float(l_key), TypeState::Stable(ty)) => {
                let l_ty = &self.parse_flt_type(*l_key);
                let r_ty = ty;

                if weight(r_ty) > 0 {
                    self.error_between_op_literal_literal(
                        op_key,
                        l_ty.clone(),
                        r_ty.clone(),
                    );
                    return TypeState::Phi(op_key);
                }

                self.error_between_op_literal(op_key, r_ty.clone(), l_ty.clone());
                TypeState::Phi(op_key)
            }
            (TypeState::Float(_), TypeState::Phi(key)) => TypeState::Phi(*key),
            (TypeState::Bool(_), TypeState::Integer(r_key, is_neg)) => {
                let l_type = BType::bool;
                let r_type = self.parse_int_type(*r_key, *is_neg);
                self.error_mismatch_type_between_literal_literal(*r_key, &l_type, &r_type);
                TypeState::Bool(op_key)
            }
            (TypeState::Bool(_), TypeState::Float(r_key)) => {
                let l_type = BType::bool;
                let r_type = self.parse_flt_type(*r_key);
                self.error_mismatch_type_between_literal_literal(*r_key, &l_type, &r_type);
                TypeState::Phi(op_key)
            }
            (TypeState::Bool(_), TypeState::Bool(_)) => TypeState::Bool(op_key),
            (TypeState::Bool(_), TypeState::Stable(r_type)) => {
                let l_ty = &BType::bool;
                let r_ty = r_type;

                if weight(r_type) > 0{
                    self.error_between_op_literal(op_key, l_ty.clone(), r_ty.clone());
                    return TypeState::Phi(op_key);
                }

                TypeState::Bool(op_key)
            }
            (TypeState::Bool(_), TypeState::Phi(key)) => TypeState::Phi(*key),
            (TypeState::Stable(l_ty), TypeState::Stable(r_ty)) => {
                if weight(l_ty) == 0 && weight(r_ty) == 0 {
                    self.error_between_op_literal_literal(
                        op_key,
                        l_ty.clone(),
                        r_ty.clone(),
                    );
                    TypeState::Phi(op_key)
                } else if weight(l_ty) == 0 && weight(r_ty) > 0 {
                    self.error_between_op_literal(op_key, l_ty.clone(), r_ty.clone());
                    return TypeState::Phi(op_key);
                } else if weight(l_ty) > 0 && weight(r_ty) == 0 {
                    self.error_between_op_literal(op_key, l_ty.clone(), r_ty.clone());
                    return TypeState::Phi(op_key);
                } else {
                    TypeState::Bool(op_key)
                }
            }
            (TypeState::Stable(ty), TypeState::Integer(r_key, is_neg)) => {
                let l_ty = ty;
                let r_ty = &self.parse_int_type(*r_key, *is_neg);
                if !is_in_same_set(l_ty, r_ty) {
                    self.error_mismatch_type_between_literal_literal(op_key, &l_ty, &r_ty);
                    return TypeState::Phi(op_key);
                }

                TypeState::Bool(op_key)
            }
            (TypeState::Stable(ty), TypeState::Float(r_key)) => {
                let l_ty = ty;
                let r_ty = &self.parse_flt_type(*r_key);
                if weight(l_ty) > 0 {
                    self.error_between_op_literal_literal(
                        op_key,
                        l_ty.clone(),
                        r_ty.clone(),
                    );
                    return TypeState::Phi(op_key);
                }

                self.error_mismatch_type_between_literal_literal(op_key, l_ty, r_ty);
                TypeState::Phi(op_key)
            }
            (TypeState::Stable(ty), TypeState::Bool(_)) => {
                let l_ty = ty;
                let r_ty = &BType::bool;

                if weight(l_ty) > 0{
                    self.error_between_op_literal(op_key, r_ty.clone(), l_ty.clone());
                    return TypeState::Phi(op_key);
                }

                TypeState::Bool(op_key)
            }
            (TypeState::Stable(_), TypeState::Phi(key)) => TypeState::Phi(*key),
            (TypeState::Phi(key), TypeState::Integer(_, _)) => TypeState::Phi(*key),
            (TypeState::Phi(key), TypeState::Float(_)) => TypeState::Phi(*key),
            (TypeState::Phi(key), TypeState::Bool(_)) => TypeState::Phi(*key),
            (TypeState::Phi(key), TypeState::Stable(_)) => TypeState::Phi(*key),
            (TypeState::Phi(key), TypeState::Phi(_)) => TypeState::Phi(*key),
        }
    }
}
