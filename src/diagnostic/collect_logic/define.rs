use crate::diagnostic::source::data::Error;
use crate::diagnostic::source::issue::{FunctionIssue, Issue, LexerIssue, ParserIssue, ScopeIssue, StructIssue, TypeIssue};
use crate::diagnostic::source::msg_data::{TokenMsgData};
use crate::lexer::tokenizer::source::interval::Interval;

impl Error{
    pub fn push_token_msg_data(&mut self, idx: usize, int: Interval, strings: Vec<String>, issue_id : u8, cond_id: u8)
    {
        let start = int.start as usize;
        let end = int.end as usize;
        let out_of_bound = idx >= self.span_ids.len();

        let span_id = if out_of_bound {
            self.span_ids[idx - 1] as usize
        }else {
            self.span_ids[idx] as usize
        };

        let line = span_id + 1;

        let issue = match issue_id{
            0 => {     //Parser Issue
                Issue::Par(ParserIssue::new_issue(strings, cond_id))
            },
            1 => {    //Function Issue
                Issue::Fn(FunctionIssue::new_issue(strings, cond_id))
            },
            2 => {    //Scope Issue
                Issue::Sc(ScopeIssue::new_issue(strings, cond_id))
            },
            3 => {    //Type Issue
                Issue::Ty(TypeIssue::new_issue(strings, cond_id))
            },
            4 => {
                Issue::St(StructIssue::new_issue(strings, cond_id))
            }
            _ => unreachable!()
        };

        self.token_msg_data.push(TokenMsgData::new(
            issue,
            line,
            start,
            end,
            span_id
        ));
    }
}


//str[0] correct part
//str[1] wrong   part
//str[n] other   part
pub(crate) trait BuildIssue {

    fn new_issue(strings: Vec<String>, id : u8) -> Self;
}





impl BuildIssue for ParserIssue{
    fn new_issue(strings: Vec<String>, id : u8) -> Self
    {
         match id{
            0 => {
                assert!(strings.len() > 0, "Vector len cannot 0");
                ParserIssue::UnExpectedToken {
                    wrong_string   : strings[0].to_string(),
                    correct_string : strings[1].to_string()
                }
            },
            1 => {
                assert!(strings.len() > 0, "Vector len cannot 0");
                ParserIssue::UnExpectedExpr {
                    wrong_string : strings[0].to_string()
                }
            },
            2 => {
                assert_eq!(strings.len(), 0);
                ParserIssue::UnclosedDelimiter
            },
            3 => {
                assert_eq!(strings.len(), 0);
                ParserIssue::ComparisonOpChained
            },
            _ => unreachable!()
        }
    }
}

impl BuildIssue for FunctionIssue{
    fn new_issue(strings: Vec<String>, id: u8) -> Self
    {
        match id {
            0 => {
                assert_eq!(strings.len(), 2);
                FunctionIssue::DuplicateFunctionName {
                    fn_name: strings[1].to_string()
                }
            },
            1 => {
                assert_eq!(strings.len(), 2);
                FunctionIssue::RetVoidButFindExpr {
                    expr_type : strings[1].to_string()
                }
            },
            2 => {
                assert_eq!(strings.len(), 2);
                FunctionIssue::RetNotVoidButNoExpr {
                    ret_type : strings[1].to_string()
                }
            },
            3 => {
                assert_eq!(strings.len(), 2);
                FunctionIssue::WrongArgcNumber {
                    corr_number : strings[0].to_string(),
                    found_number: strings[1].to_string()
                }
            }
            _ => unreachable!()
        }
    }
}

impl BuildIssue for ScopeIssue{
    fn new_issue(strings: Vec<String>, id: u8) -> Self
    {
        match id{
            0 => {
                assert_eq!(strings.len(), 2);
                ScopeIssue::VariableNotInScope {
                    var_name: strings[1].to_string()
                }
            },
            1 => {
                assert_eq!(strings.len(), 2);
                ScopeIssue::FunctionNotFound {
                    fn_name: strings[1].to_string()
                }
            },
            2 => {
                assert_eq!(strings.len(), 2);
                ScopeIssue::OutOfLoop {
                    kw : strings[1].to_string()
                }
            },
            3 => {
                assert_eq!(strings.len(), 2);
                ScopeIssue::SpecialTypeNotFound {
                    name : strings[1].to_string()
                }
            }
            _ => unreachable!()
        }
    }
}

impl BuildIssue for TypeIssue{
    fn new_issue(strings: Vec<String>, id: u8) -> Self
    {
        match id {
            0 => {
                assert_eq!(strings.len(), 3);
                TypeIssue::WrongLiteralCombine {
                    op_string : strings[2].to_string(),
                    correct_literal_type : strings[0].to_string(),
                    error_literal_type   : strings[1].to_string(),
                }
            },
            1 => {
                assert_eq!(strings.len(), 2);
                TypeIssue::LiteralOutOfRange {
                    expected_type_string : strings[1].to_string()
                }
            },
            2 => {
                assert_eq!(strings.len(), 2);
                TypeIssue::MismatchType {
                    expected_type : strings[0].to_string(),
                    actual_type   : strings[1].to_string()
                }
            },
            3 => {
                assert_eq!(strings.len(), 2);
                TypeIssue::ExpressionOutOfRange {
                    expected_type_string : strings[1].to_string()
                }
            },
            4 => {
                assert_eq!(strings.len(), 3);
                TypeIssue::UnaryMismatchType {
                    unary_op : strings[3].to_string(),
                    right_type : strings[2].to_string()
                }
            },
            _ => unreachable!()
        }
    }
}

impl BuildIssue for StructIssue{
    fn new_issue(strings: Vec<String>, id: u8) -> Self
    {
        match id {
            0 => {
                assert_eq!(strings.len(), 3);
                StructIssue::FieldNotFound {
                    struct_name : strings[2].to_string(),
                    field_name  : strings[1].to_string()
                }
            },
            1 => {
                assert_eq!(strings.len(), 2);
                StructIssue::FieldDuplicateSpecified {
                    field_name : strings[1].to_string()
                }
            },
            2 => {
                assert_eq!(strings.len(), 3);
                StructIssue::MissingField {
                    struct_name : strings[1].to_string(),
                    field_name  : strings[2].to_string()
                }
            }
            _ => unreachable!()
        }
    }
}





