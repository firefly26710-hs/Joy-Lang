use crate::lexer::tokenizer::source::token::Token;
use crate::parser::center::par::Parser;
use crate::diagnostic::source::issue::ParserIssue;
use crate::parser::diagnostic::source::msg_data::ParserMsgData;
use crate::parser::tree::data::node::Key;

impl Parser {
    // pub fn error_unexpected_token(&mut self, correct_token: &Token, wrong_tok_key: usize) {
    //     self.error.has_error = true;
    //     
    //     let span_id = if wrong_tok_key >= self.error.span_ids.len() {
    //         self.error.span_ids[wrong_tok_key - 1] as usize
    //     } else {
    //         self.error.span_ids[wrong_tok_key] as usize
    //     };
    //     let line = span_id + 1;
    // 
    //     let interval = if wrong_tok_key >= self.intervals.len() {
    //         &self.intervals[wrong_tok_key - 1]
    //     } else {
    //         &self.intervals[wrong_tok_key]
    //     };
    //     let (start, end) = interval.get();
    //     let wrong_string = self.input[start..end].to_string();
    //     let correct_string = from_tok_to_string(correct_token).to_string();
    // 
    //     let issue = ParserIssue::UnExpectedToken {
    //         wrong_string,
    //         correct_string,
    //     };
    //     
    // 
    //     self.error
    //         .par_msg_data
    //         .push(ParserMsgData::new(issue.clone(), line, start, end, span_id));
    // }
    // 
    // pub fn error_unexpected_expression(&mut self, wrong_tok_key: usize) {
    //     self.error.has_error = true;
    //     let span_id = self.error.span_ids[wrong_tok_key] as usize;
    //     let line = span_id + 1;
    // 
    //     let interval = &self.intervals[wrong_tok_key];
    // 
    //     let (start, end) = interval.get();
    // 
    //     let wrong_string = self.input[start..end].to_string();
    //     let issue = ParserIssue::UnExpectedExpr { wrong_string };
    // 
    //     self.error
    //         .par_msg_data
    //         .push(ParserMsgData::new(issue.clone(), line, start, end, span_id));
    // }
    // 
    // pub fn error_unclosed_delimiter_token(&mut self, wrong_start_key: Key) {
    //     self.error.has_error = true;
    // 
    //     let span_id = if wrong_start_key as usize == self.error.span_ids.len() {
    //         self.error.span_ids[(wrong_start_key - 1) as usize] as usize
    //     } else {
    //         self.error.span_ids[wrong_start_key as usize] as usize
    //     };
    //     let line = span_id + 1;
    // 
    //     let interval = if wrong_start_key as usize == self.intervals.len() {
    //         &self.intervals[(wrong_start_key - 1) as usize]
    //     } else {
    //         &self.intervals[wrong_start_key as usize]
    //     };
    // 
    //     let (start, end) = interval.get();
    // 
    //     let issue = ParserIssue::UnclosedDelimiter;
    // 
    //     self.error
    //         .par_msg_data
    //         .push(ParserMsgData::new(issue.clone(), line, start, end, span_id));
    // }
    // 
    // pub fn error_comparison_op_chained(&mut self, op_key: Key) {
    //     self.error.has_error = true;
    //     let span_id = self.error.span_ids[op_key as usize] as usize;
    //     let line = span_id + 1;
    // 
    //     let interval = &self.intervals[op_key as usize];
    // 
    //     let (start, end) = interval.get();
    // 
    //     let issue = ParserIssue::ComparisonOpChained;
    // 
    //     self.error
    //         .par_msg_data
    //         .push(ParserMsgData::new(issue.clone(), line, start, end, span_id));
    // }
}


