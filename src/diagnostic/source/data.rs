use crate::diagnostic::source::msg_data::{StringMsgData, TokenMsgData};
use crate::parser::diagnostic::source::msg_data::ParserMsgData;
use crate::semantic::diagnostic::data::func_msg_data::FuncMsgData;
use crate::semantic::diagnostic::data::scope_msg_data::ScopeMsgData;
use crate::semantic::diagnostic::data::type_msg_data::TypeMsgData;

pub type SpanStart = usize;
pub type SpanLength = usize;
pub type ColStart = u32;
pub type ColEnd = u32;

#[derive(Debug, Clone, PartialEq)]

pub struct Error {
    pub string_msg_data: Vec<StringMsgData>,
    pub token_msg_data : Vec<TokenMsgData>,
    pub par_msg_data: Vec<ParserMsgData>,
    pub type_msg_data: Vec<TypeMsgData>,
    pub scope_msg_data: Vec<ScopeMsgData>,
    pub func_msg_data: Vec<FuncMsgData>,

    pub file_name: String,
    pub spans: Vec<(SpanStart, SpanLength)>,
    pub span_ids: Vec<u32>,
    pub span_start: u32,
    pub span_id: u32,
    pub line: u32,
    pub has_error: bool,
}

impl Error {
    pub fn init(file_name: String, alloc_size: usize) -> Self {
        Self {
            string_msg_data: Vec::with_capacity(alloc_size),
            token_msg_data : Vec::with_capacity(alloc_size),
            par_msg_data: Vec::with_capacity(alloc_size),
            type_msg_data: Vec::with_capacity(alloc_size),
            scope_msg_data: Vec::with_capacity(alloc_size),
            func_msg_data: Vec::with_capacity(alloc_size),
            file_name,
            spans: Vec::with_capacity(alloc_size),
            span_ids: Vec::with_capacity(alloc_size),

            span_start: 0,
            span_id: 0,
            line: 1,
            has_error: false,
        }
    }
}
