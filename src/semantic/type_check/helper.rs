use crate::parser::tree::data::node::Key;
use crate::semantic::center::sema::Semantic;
use crate::semantic::symbol::data::typ::Type;

impl Semantic {
    pub fn parse_int_type(&mut self, key: Key, is_neg: bool) -> Type {
        if is_neg {
            self.parse_neg_type(key)
        } else {
            self.parse_pos_type(key)
        }
    }
    fn parse_neg_type(&mut self, key: Key) -> Type {
        let interval = &self.intervals[key as usize];
        let start = interval.start as usize;
        let end = interval.end as usize;
        let int_val: u128 = self.input[start..end].parse().unwrap();

        match int_val {
            0..=128 => Type::i8,
            0..=32768 => Type::i16,
            0..=2147483648 => Type::i32,
            0..=9223372036854775808 => Type::i64,
            0..=170141183460469231731687303715884105728 => Type::i128,
            _ => unreachable!(),
        }
    }
    fn parse_pos_type(&mut self, key: Key) -> Type {
        let interval = &self.intervals[key as usize];
        let start = interval.start as usize;
        let end = interval.end as usize;
        let int_val: u128 = self.input[start..end].parse().unwrap();

        match int_val {
            0..=127 => Type::i8,
            0..=32767 => Type::i16,
            0..=2147483647 => Type::i32,
            0..=9223372036854775807 => Type::i64,
            0..=170141183460469231731687303715884105727 => Type::i128,
            _ => unreachable!(),
        }
    }

    pub fn parse_flt_type(&mut self, key: Key) -> Type {
        let interval = &self.intervals[key as usize];
        let start = interval.start as usize;
        let end = interval.end as usize;
        let flt_val: f64 = match self.input[start..end].parse() {
            Ok(val) => val,
            _ => panic!("Parse Float Error"),
        };

        match flt_val {
            0.0..=3.40282347e+38 => Type::f32,
            0.0..=1.7976931348623157e+308 => Type::f64,
            _ => unreachable!(),
        }
    }
}

pub fn is_in_same_set(type_a: &Type, type_b: &Type) -> bool {
    if in_range(type_a, 0, 10) && in_range(type_b, 0, 10) {
        true
    } else if in_range(type_a, 10, 20) && in_range(type_b, 10, 20) {
        true
    } else if mem_size(type_a) == 0 && mem_size(type_b) == 0 {
        true
    } else {
        false
    }
}

pub fn in_range(ty: &Type, min: i32, max: i32) -> bool {
    min < mem_size(ty) && mem_size(ty) < max
}

pub fn mem_size(ty: &Type) -> i32 {
    match ty {
        Type::bool => 0, // only 1 bit in memory, so we define -
        Type::i8 => 1,
        Type::i16 => 2,
        Type::i32 => 3,
        Type::i64 => 4,
        Type::i128 => 5,
        Type::f32 => 11,
        Type::f64 => 12,
        _ => unreachable!(),
    }
}
