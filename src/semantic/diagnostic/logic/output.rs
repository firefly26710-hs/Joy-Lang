use crate::diagnostic::source::issue::{FunctionIssue, ParserIssue, ScopeIssue, TypeIssue};
use crate::parser::diagnostic::source::msg_data::ParserMsgData;
use crate::semantic::center::sema::Semantic;
use crate::semantic::diagnostic::data::func_msg_data::FuncMsgData;
use crate::semantic::diagnostic::data::scope_msg_data::ScopeMsgData;
use crate::semantic::diagnostic::data::type_msg_data::TypeMsgData;
use colored::Colorize;
use std::process::exit;
use crate::diagnostic::output_logic::define::PrintMsg;

impl Semantic {
    pub fn output_semantic_error(&self) {
        if self.error.has_error {
            for msg_data in &self.error.token_msg_data {
                msg_data.build_message(&self.error, &self.input)
            }
            exit(1);
        }
        // for msg_data in &self.error.par_msg_data {
        //     let data = msg_data;
        //     self.build_par_message(data);
        // }
        //
        // for msg_data in &self.error.type_msg_data {
        //     let data = msg_data;
        //     self.build_type_message(data);
        // }
        // for msg_data in &self.error.scope_msg_data {
        //     let data = msg_data;
        //     self.build_scope_message(data);
        // }
        //
        // for msg_data in &self.error.func_msg_data {
        //     let data = msg_data;
        //     self.build_func_message(data);
        // }
    }

    pub fn build_type_message(&self, msg_data: &TypeMsgData) {
        let issue = &msg_data.issue;
        let line = msg_data.line.to_string().blue().bold();
        let wrong_tok_start = msg_data.token_start;
        let wrong_tok_end = msg_data.token_end;

        let span_id = msg_data.span_id;
        let span = self.error.spans[span_id];
        let span_start = span.0 as usize;
        let span_length = span.1 as usize;
        let mut sentence = &self.input[span_start..span_length];

        if sentence.contains("\n") {
            let length = sentence.len();
            sentence = &sentence[..length - 1];
        }

        let rlt_start = wrong_tok_start - span_start;
        let rlt_end = wrong_tok_end - span_start;

        let left_correct_part = &sentence[0..rlt_start];
        let wrong_part = &sentence[rlt_start..rlt_end].red();
        let right_correct_part = &sentence[rlt_end..];

        let mut space = String::new();
        for _ in 0..left_correct_part.len() {
            space.push_str(" ");
        }

        let file_name = &self.error.file_name;
        let error = "error".red();
        let col = (rlt_start + 1).to_string().blue().bold();

        let mut no_color_notices = "^".to_string();
        for _ in 0..wrong_part.len() - 1 {
            no_color_notices.push_str("~");
        }
        let yellow_notices = no_color_notices.yellow();

        let info = match issue {
            TypeIssue::MismatchBetweenOpLiteral {
                op_string,
                correct_literal_type,
                error_literal_type,
            } => match op_string.as_str() {
                "+" => {
                    format!("cannot add {correct_literal_type} to {error_literal_type}")
                }
                "-" => {
                    format!("cannot subtract {correct_literal_type} to {error_literal_type}")
                }
                "*" => {
                    format!("cannot multiply {correct_literal_type} to {error_literal_type}")
                }
                "/" => {
                    format!("cannot add {correct_literal_type} to {error_literal_type}")
                }
                ">" | ">=" | "<" | "<=" | "==" => {
                    format!("cannot compare {correct_literal_type} with {error_literal_type}")
                }
                _ => unreachable!(),
            }
            .to_string(),
            TypeIssue::MismatchBetweenLiteralOpLiteral {
                op_string,
                left_literal_type,
                right_literal_type,
            } => {
                format!("cannot '{op_string}' with {left_literal_type} and {right_literal_type}")
            }
            TypeIssue::LiteralOutOfRange {
                expected_type_string,
            } => {
                format!("literal out of range for {expected_type_string}")
            }
            TypeIssue::MismatchType {
                expected_type,
                actual_type,
            } => {
                format!("expected {expected_type}, found {actual_type}")
            }
            TypeIssue::UnaryMismatchType {
                unary_op,
                right_type,
            } => match unary_op.as_str() {
                "-" => format!("cannot apply unary operator 'subtract' to the type {right_type}"),
                "not" => format!("cannot apply unary operator 'not' to the type {right_type}"),
                _ => unreachable!(),
            },
            TypeIssue::ExpressionOutOfRange {
                expected_type_string,
            } => {
                format!("expression out of range for {expected_type_string}")
            }
        };

        println!("{file_name}:{line}:{col}: {error}: {info} ");
        println!(
            "{:>5}|   {left_correct_part}{wrong_part}{right_correct_part}",
            line
        );
        println!("{:>5}|   {space}{yellow_notices}", " ");
    }

    pub fn build_scope_message(&self, msg_data: &ScopeMsgData) {
        let issue = &msg_data.issue;
        let line = msg_data.line.to_string().blue().bold();
        let wrong_tok_start = msg_data.token_start;
        let wrong_tok_end = msg_data.token_end;

        let span_id = msg_data.span_id;
        let span = self.error.spans[span_id];
        let span_start = span.0 as usize;
        let span_length = span.1 as usize;
        let mut sentence = &self.input[span_start..span_length];

        if sentence.contains("\n") {
            let length = sentence.len();
            sentence = &sentence[..length - 1];
        }

        let rlt_start = wrong_tok_start - span_start;
        let rlt_end = wrong_tok_end - span_start;

        let left_correct_part = &sentence[0..rlt_start];
        let wrong_part = &sentence[rlt_start..rlt_end].red();
        let right_correct_part = &sentence[rlt_end..];

        let mut space = String::new();
        for _ in 0..left_correct_part.len() {
            space.push_str(" ");
        }

        let file_name = &self.error.file_name;
        let error = "error".red();
        let col = (rlt_start + 1).to_string().blue().bold();

        let mut no_color_notices = "^".to_string();
        for _ in 0..wrong_part.len() - 1 {
            no_color_notices.push_str("~");
        }
        let yellow_notices = no_color_notices.yellow();

        let info = match issue {
            ScopeIssue::VariableNotInScope { var_string } => {
                format!("cannot find value '{var_string}' in this scope")
            }
            ScopeIssue::OutOfLoop { kw } => {
                format!("'{kw}' outside of a loop")
            }
            ScopeIssue::FunctionNotFound { unknown_fn_string } => {
                format!("cannot find function '{unknown_fn_string}'")
            }
        };

        println!("{file_name}:{line}:{col}: {error}: {info} ");
        println!(
            "{:>5}|   {left_correct_part}{wrong_part}{right_correct_part}",
            line
        );
        println!("{:>5}|   {space}{yellow_notices}", " ");
    }

    pub fn build_func_message(&self, msg_data: &FuncMsgData) {
        let issue = &msg_data.issue;
        let line = msg_data.line.to_string().blue().bold();
        let wrong_tok_start = msg_data.token_start;
        let wrong_tok_end = msg_data.token_end;

        let span_id = msg_data.span_id;
        let span = self.error.spans[span_id];
        let span_start = span.0 as usize;
        let span_length = span.1 as usize;
        let mut sentence = &self.input[span_start..span_length];

        if sentence.contains("\n") {
            let length = sentence.len();
            sentence = &sentence[..length - 1];
        }
        let rlt_start = wrong_tok_start - span_start;
        let rlt_end = wrong_tok_end - span_start;

        let left_correct_part = &sentence[0..rlt_start];
        let wrong_part = &sentence[rlt_start..rlt_end].red();
        let right_correct_part = &sentence[rlt_end..];

        let mut space = String::new();
        for _ in 0..left_correct_part.len() {
            space.push_str(" ");
        }

        let file_name = &self.error.file_name;
        let error = "error".red();
        let col = (rlt_start + 1).to_string().blue().bold();

        let mut no_color_notices = "^".to_string();
        for _ in 0..wrong_part.len() - 1 {
            no_color_notices.push_str("~");
        }
        let yellow_notices = no_color_notices.yellow();

        let info = match issue {
            FunctionIssue::DuplicateFunctionName { fn_string } => {
                format!("the name {fn_string} is defined multiple times")
            }
            FunctionIssue::RetVoidButFindExpr { expr_type } => {
                format!("expected return type void, found type {expr_type}")
            }
            FunctionIssue::RetNotVoidButNoExpr { ret_type } => {
                format!("expected return type {ret_type}, found type void")
            }
        };

        println!("{file_name}:{line}:{col}: {error}: {info} ");
        println!(
            "{:>5}|   {left_correct_part}{wrong_part}{right_correct_part}",
            line
        );
        println!("{:>5}|   {space}{yellow_notices}", " ");
    }

    pub fn build_par_message(&self, msg_data: &ParserMsgData) {
        let issue = &msg_data.issue;
        let line = msg_data.line.to_string().blue().bold();
        let wrong_tok_start = msg_data.token_start;
        let wrong_tok_end = msg_data.token_end;

        let span_id = msg_data.span_id;
        let span = self.error.spans[span_id];
        let span_start = span.0 as usize;
        let span_length = span.1 as usize;
        let mut sentence = &self.input[span_start..span_length];

        if sentence.contains("\n") {
            let length = sentence.len();
            sentence = &sentence[..length - 1];
        }
        let rlt_start = wrong_tok_start - span_start;
        let rlt_end = wrong_tok_end - span_start;

        let left_correct_part = &sentence[0..rlt_start];
        let wrong_part = &sentence[rlt_start..rlt_end].red();
        let right_correct_part = &sentence[rlt_end..];

        let mut space = String::new();
        for _ in 0..left_correct_part.len() {
            space.push_str(" ");
        }

        let file_name = &self.error.file_name;
        let error = "error".red();
        let col = (rlt_start + 1).to_string().blue().bold();

        let mut no_color_notices = "^".to_string();
        for _ in 0..wrong_part.len() - 1 {
            no_color_notices.push_str("~");
        }
        let yellow_notices = no_color_notices.yellow();

        let info = match issue {
            ParserIssue::UnExpectedToken {
                wrong_string,
                correct_string,
            } => {
                format!("expected {:?}, find {:?}", correct_string, wrong_string)
            }

            ParserIssue::UnclosedDelimiter => "unclosed delimiter".to_string(),

            ParserIssue::UnExpectedExpr { wrong_string } => {
                format!("expected expression, find {:?}", wrong_string)
            }

            ParserIssue::ComparisonOpChained => {
                "comparison operators cannot be chained".to_string()
            }
        };

        println!("{file_name}:{line}:{col}: {error}: {info} ");
        println!(
            "{:>5}|   {left_correct_part}{wrong_part}{right_correct_part}",
            line
        );
        println!("{:>5}|   {space}{yellow_notices}", " ");
    }
}
