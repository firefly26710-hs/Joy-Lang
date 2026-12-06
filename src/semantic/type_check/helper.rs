use crate::parser::tree::data::node::Key;
use crate::semantic::center::sema::Semantic;
use crate::semantic::symbol::data::btype::BType;

impl Semantic{


    pub fn parse_int_type(&mut self, key : Key, is_neg : bool) -> BType {
        if is_neg{self.parse_neg_type(key)}
        else{self.parse_pos_type(key)}
    }
    fn parse_neg_type(&mut self, key : Key) -> BType {
        let interval = &self.intervals[key as usize];
        let start = interval.start as usize;
        let end = interval.end as usize;
        let int_val: u128  = self.input[start..end].parse().unwrap();

        match int_val{
            0..=128 => BType::i8,
            0..=32768 => BType::i16,
            0..=2147483648 => BType::i32,
            0..=9223372036854775808 => BType::i64,
            0..=170141183460469231731687303715884105728 => BType::i128,
            _ => unreachable!()
        }
    }
    fn parse_pos_type(&mut self, key : Key) -> BType {
        let interval = &self.intervals[key as usize];
        let start = interval.start as usize;
        let end = interval.end as usize;
        let int_val: u128 = self.input[start..end].parse().unwrap();

        match int_val{
            0..=127 => BType::i8,
            0..=32767 => BType::i16,
            0..=2147483647 => BType::i32,
            0..=9223372036854775807 => BType::i64,
            0..=170141183460469231731687303715884105727 => BType::i128,
            _ => unreachable!()
        }
    }
    

    pub fn parse_flt_type(&mut self, key: Key) -> BType {
        let interval = &self.intervals[key as usize];
        let start = interval.start as usize;
        let end = interval.end as usize;
        let flt_val: f64 = match self.input[start..end].parse() {
            Ok(val) => val,
            _ => panic!("Parse Float Error")
        };



        match flt_val{
            0.0..=3.40282347e+38 => BType::f32,
            0.0..=1.7976931348623157e+308=> BType::f64,
            _ => unreachable!()
        }
    }
    
}

pub fn is_in_same_set(type_a : &BType, type_b : &BType) -> bool{
    let weight_a = weight(type_a);
    let weight_b = weight(type_b);
    if weight_a > 0 && weight_a < 10 && weight_b > 0 && weight_b < 10{
        true
    }else if weight_a > 10 && weight_a < 20 && weight_b > 10 && weight_b < 20{
        true
    }else if weight_a == 0 && weight_b == 0{
        true
    }else{
        false
    }
}






pub fn weight(ty : &BType) -> i32{
    match ty {
        BType::bool => 0,
        BType::i8   => 1,
        BType::i16  => 2,
        BType::i32  => 3,
        BType::i64  => 4,
        BType::i128 => 5,
        BType::f32  => 11,
        BType::f64  => 12,
        _ => unreachable!()
    }
}
