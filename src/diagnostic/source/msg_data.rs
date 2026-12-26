use crate::diagnostic::source::issue::{Issue, LexerIssue};

#[derive(Debug, Clone, PartialEq)]
pub struct StringMsgData {
    pub issue: LexerIssue,
    pub line: usize,
    pub rlt_col_start: usize,
    pub rlt_col_end: usize,
    pub span_id: usize,
}

impl StringMsgData {
    pub fn new(
        issue: LexerIssue,
        line: usize,
        rlt_col_start: usize,
        rlt_col_end: usize,
        span_id: usize,
    ) -> Self {
        Self {
            issue,
            line,
            rlt_col_start,
            rlt_col_end,
            span_id,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct TokenMsgData {
    pub issue: Issue,
    pub line: usize,
    pub token_start: usize,
    pub token_end: usize,
    pub span_id: usize,
}

impl TokenMsgData {
    pub fn new(
        issue: Issue,
        line: usize,
        token_start: usize,
        token_end: usize,
        span_id: usize,
    ) -> Self {
        Self {
            issue,
            line,
            token_start,
            token_end,
            span_id,
        }
    }
}

