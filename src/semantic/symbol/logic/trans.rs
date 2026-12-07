use crate::parser::tree::data::node::Key;
use crate::semantic::center::sema::Semantic;
use crate::semantic::symbol::data::typ::Type;
use crate::semantic::symbol::StType::StType;

impl Semantic{
    pub fn trans_to_st_type(&self, type_key : Key) -> StType{
        let (start, end) = self.intervals[type_key as usize].get();
        let str = &self.input[start..end];

        match str{
            "i8"  => StType::BType(Type::i8),
            "i16" => StType::BType(Type::i16),
            "i32" => StType::BType(Type::i32),
            "i64" => StType::BType(Type::i64),
            "i128"=> StType::BType(Type::i128),
            "f32" => StType::BType(Type::f32),
            "f64" => StType::BType(Type::f64),
            "bool"=> StType::BType(Type::bool),
            "void"=> StType::BType(Type::void),
            _     => StType::SType(type_key)
        }

    }


}