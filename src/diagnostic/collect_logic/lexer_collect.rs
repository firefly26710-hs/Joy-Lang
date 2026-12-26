use crate::diagnostic::source::issue::LexerIssue;
use crate::diagnostic::source::msg_data::StringMsgData;
use crate::lexer::center::lex::Lexer;

impl Lexer {
    pub fn collection_illegal_issue(&mut self) {
        self.error.has_error = true;

        let rlt_col_start = self.tokenizer.current - self.error.span_start - 1;
        let rlt_col_end = self.tokenizer.current - self.error.span_start;

        let line = self.error.line;
        
        self.error.string_msg_data.push(StringMsgData::new(
            LexerIssue::IllegalToken,
            line as usize,
            rlt_col_start as usize,
            rlt_col_end as usize,
            self.error.span_id as usize,
        ));
    }

    
}


