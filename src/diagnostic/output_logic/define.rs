use crate::diagnostic::source::data::Error;
use crate::diagnostic::source::issue::{
    FunctionIssue, Issue, LexerIssue, ParserIssue, ScopeIssue, StructIssue, TypeIssue,
};
use crate::diagnostic::source::msg_data::{StringMsgData, TokenMsgData};
use colored::Colorize;

pub(crate) trait PrintMsg {
    fn build_message(&self, e: &Error, input: &str);
}

pub(crate) trait IssueInfo {
    fn get_issue_info(&self) -> String;
}

impl PrintMsg for StringMsgData {
    fn build_message(&self, e: &Error, input: &str) {
        let issue = &self.issue;
        let span_id = self.span_id;
        let span = e.spans[span_id];
        let span_start = span.0;
        let span_end = span.1;
        let line = self.line.to_string().blue().bold();
        let rlt_col_start = self.rlt_col_start;
        let rlt_col_end = self.rlt_col_end;

        let sentence = &input[span_start..span_end];
        let sentence_end = sentence.len();

        let left_correct_part = &sentence[0..rlt_col_start];
        let wrong_part = &sentence[rlt_col_start..rlt_col_end].red();
        let right_correct_part = if sentence.ends_with("\n") {
            &sentence[rlt_col_end..sentence_end - 1]
        } else {
            &sentence[rlt_col_end..sentence_end]
        };

        let mut space = String::new();
        for _ in 0..left_correct_part.len() {
            space.push_str(" ");
        }

        let file_name = &e.file_name;
        let error = "error".red();
        let col = (rlt_col_start + 1).to_string().blue().bold();

        let mut no_color_notices = "^".to_string();
        for _ in 0..wrong_part.len() - 1 {
            no_color_notices.push_str("~");
        }
        let yellow_notices = no_color_notices.yellow();

        let mut info = issue.get_issue_info();
        info.push_str(wrong_part);
        println!("{file_name}:{line}:{col}: {error}: {info} ");
        println!(
            "{:>5}|   {left_correct_part}{wrong_part}{right_correct_part}",
            line
        );
        println!("{:>5}|   {space}{yellow_notices}", " ");
    }
}

impl PrintMsg for TokenMsgData {
    fn build_message(&self, e: &Error, input: &str) {
        let issue = &self.issue;
        let line = self.line.to_string().blue().bold();
        let wrong_tok_start = self.token_start;
        let wrong_tok_end = self.token_end;

        let span_id = self.span_id;
        let span = e.spans[span_id];
        let span_start = span.0 as usize;
        let span_length = span.1 as usize;
        let mut sentence = &input[span_start..span_length];

        if sentence.ends_with("\n") {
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

        let file_name = &e.file_name;
        let error = "error".red();
        let col = (rlt_start + 1).to_string().blue().bold();

        let mut no_color_notices = "^".to_string();
        for _ in 0..wrong_part.len() - 1 {
            no_color_notices.push_str("~");
        }
        let yellow_notices = no_color_notices.yellow();

        let info = issue.get_issue_info();
        println!("{file_name}:{line}:{col}: {error}: {info} ");
        println!(
            "{:>5}|   {left_correct_part}{wrong_part}{right_correct_part}",
            line
        );
        println!("{:>5}|   {space}{yellow_notices}", " ");
    }
}

impl IssueInfo for LexerIssue {
    fn get_issue_info(&self) -> String {
        match self {
            LexerIssue::IllegalToken => "illegal token: ".to_string(),
        }
    }
}
impl IssueInfo for Issue {
    fn get_issue_info(&self) -> String {
        match self {
            Issue::Par(p) => p.get_issue_info(),
            Issue::Fn(f) => f.get_issue_info(),
            Issue::Sc(s) => s.get_issue_info(),
            Issue::Ty(t) => t.get_issue_info(),
            Issue::St(st) => st.get_issue_info(),
        }
    }
}

impl IssueInfo for ParserIssue {
    fn get_issue_info(&self) -> String {
        match self {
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
        }
    }
}

impl IssueInfo for FunctionIssue {
    fn get_issue_info(&self) -> String {
        match self {
            FunctionIssue::DuplicateFunctionName { fn_name: fn_string } => {
                format!("the name {fn_string} is defined multiple times")
            }
            FunctionIssue::RetVoidButFindExpr { expr_type } => {
                format!("expected return type void, found type {expr_type}")
            }
            FunctionIssue::RetNotVoidButNoExpr { ret_type } => {
                format!("expected return type {ret_type}, found type void")
            }
            FunctionIssue::WrongArgcNumber {
                corr_number,
                found_number,
            } => {
                format!(
                    "this function takes {corr_number} arguments but {found_number} argument was supplied"
                )
            }
        }
    }
}

impl IssueInfo for ScopeIssue {
    fn get_issue_info(&self) -> String {
        match self {
            ScopeIssue::VariableNotInScope {
                var_name: var_string,
            } => {
                format!("cannot find value '{var_string}' in this scope")
            }
            ScopeIssue::OutOfLoop { kw } => {
                format!("'{kw}' outside of a loop")
            }
            ScopeIssue::FunctionNotFound {
                fn_name: unknown_fn_string,
            } => {
                format!("cannot find function '{unknown_fn_string}'")
            }
            ScopeIssue::SpecialTypeNotFound { name } => {
                format!("cannot find struct type '{name}'")
            }
        }
    }
}

impl IssueInfo for TypeIssue {
    fn get_issue_info(&self) -> String {
        match self {
            TypeIssue::WrongLiteralCombine {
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
                    format!("cannot divide {correct_literal_type} by {error_literal_type}")
                }
                ">" | ">=" | "<" | "<=" | "==" => {
                    format!("cannot compare {correct_literal_type} with {error_literal_type}")
                }
                "and" => {
                    format!("cannot logic and {correct_literal_type} with {error_literal_type}")
                }
                "or" => {
                    format!("cannot logic or {correct_literal_type} with {error_literal_type}")
                }
                _ => {
                    unreachable!()
                }
            }
            .to_string(),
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
        }
    }
}

impl IssueInfo for StructIssue {
    fn get_issue_info(&self) -> String {
        match self {
            StructIssue::FieldNotFound {
                struct_name,
                field_name,
            } => {
                format!("struct '{struct_name}' has no field named `{field_name}`")
            }
            StructIssue::FieldDuplicateSpecified { field_name } => {
                format!("field '{field_name}' specified more than once")
            }
            StructIssue::MissingField {
                struct_name,
                field_name,
            } => {
                format!("missing field '{field_name}' in initializer of '{struct_name}'")
            }
        }
    }
}
