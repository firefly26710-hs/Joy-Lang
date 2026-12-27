#![allow(non_camel_case_types)]

use crate::semantic::symbol::st_type::StType;

#[derive(Debug, Clone, PartialEq, Copy)]
pub enum Type {
    i8,
    i16,
    i32,
    i64,
    i128,
    f32,
    f64,
    bool,
    void,
    phi,
}

impl Type {
    pub fn as_st_type(self) -> StType {
        StType::BType(self)
    }
}
