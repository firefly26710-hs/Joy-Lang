use crate::parser::tree::data::ast::NONE;
use crate::parser::tree::data::node::Key;
use crate::lexer::tokenizer::source::token::Token;
use crate::semantic::symbol::st_type::StType;
use crate::semantic::center::sema::Semantic;
use crate::semantic::symbol::data::typ::Type;

impl Semantic{
    pub fn as_string(&self, op_key: usize) -> String {
        let interval = &self.intervals[op_key];
        let start = interval.start as usize;
        let end = interval.end as usize;
        let str = &self.input[start..end];

        str.to_string()
    }

    pub fn from_type_to_string(&self, ty: StType) -> String {
        match ty {
            StType::BType(ty) => from_btype_to_string(ty),
            StType::SType(key) => {
                let (start, end) = self.intervals[key as usize].get();
                self.input[start..end].to_string()
            }
        }
    }

    pub fn from_type_to_typestate_string(&self, ty: &StType) -> String {
        match ty {
            StType::BType(ty) => {
                match ty{
                    Type::i8 | Type::i16 | Type::i32 | Type::i64 | Type::i128
                    => "integer".to_string(),
                    Type::f32 | Type::f64
                    => "float".to_string(),
                    Type::void
                    => "void".to_string(),
                    Type::bool
                    => "bool".to_string(),
                    _ => unreachable!()
                }

            }
            StType::SType(key) => {
                self.as_string(*key as usize)
            }
        }
    }


}

pub fn from_btype_to_string(ty: Type) -> String {
    match ty {
        Type::i8 => "i8",
        Type::i16 => "i16",
        Type::i32 => "i32",
        Type::i64 => "i64",
        Type::i128 => "i128",
        Type::f32 => "f32",
        Type::f64 => "f64",
        Type::bool => "bool",
        Type::phi => "phi",
        _ => unreachable!(),
    }.to_string()
}

impl Semantic{
    pub fn get_min_and_max_key(&self, rhs: usize) -> (usize, usize) {
        let mut max_key = Key::MIN;
        let mut min_key = Key::MAX;
        self.dfs(rhs, &mut max_key, &mut min_key);

        (min_key as usize, max_key as usize)
    }
    pub fn dfs(&self, expr_idx: usize, max_key: &mut Key, min_key: &mut Key) {
        let node = &self.nodes[expr_idx];
        let mut key = node.key;
        let tok = &node.token;
        let (span_start, span_end) = node.u32_get();
        if matches!(tok, Token::FnCallKw | Token::StructCallKw) {
            let edges = &self.edges[span_start as usize..=span_end as usize];
            if edges.len() > 1 {
                *min_key = self.nodes[edges[0] as usize].key;
                *max_key = self.nodes[*edges.last().unwrap() as usize].key + 1;
                return;
            } else {
                *min_key = self.nodes[edges[0] as usize].key;
                *max_key = self.nodes[edges[0] as usize].key + 1;
                return;
            }
        }

        *max_key = *max_key.max(&mut key);
        *min_key = *min_key.min(&mut key);

        if span_start == NONE && span_end == NONE {
            return;
        }

        let lhs = self.edges[span_start as usize..=span_end as usize][0];
        let rhs = self.edges[span_start as usize..=span_end as usize][1];

        if lhs != NONE {
            self.dfs(lhs as usize, max_key, min_key);
        }
        self.dfs(rhs as usize, max_key, min_key);
    }


}




