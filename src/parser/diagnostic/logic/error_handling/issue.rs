use crate::lexer::tokenizer::source::token::Token;
use crate::parser::diagnostic::source::issue::{ExprIssue, ParserIssue};
use crate::parser::diagnostic::source::msg_data::ParserMsgData;
use crate::parser::tree::node::Key;
use crate::parser::center::par::Parser;
use crate::parser::tree::ast::NodeIdx;
use crate::semantic::symbol::data::ty::Type;

impl Parser{
    pub fn unexpected_expression_issue(&mut self) -> ParserIssue {
        self.error.has_error = true;

        let wrong_tok_key = self.current;

        let span_id = self.error.span_ids[wrong_tok_key as usize] as usize;
        let (start, end) = self.intervals[wrong_tok_key as usize].get();

        let wrong_string = self.input[start..end].to_string();

        let issue = ParserIssue::UnExpectedExpr{wrong_string};

        self.error.par_msg_data.push(
            ParserMsgData::new(
                issue.clone(),
                span_id + 1,
                start,
                end,
                span_id
            )
        );

        issue
    }







    pub fn comparison_op_chained_issue(&mut self, key : Key) -> ParserIssue {
        self.error.has_error = true;
        let second_comp_op_key = key as usize;

        let span_id = self.error.span_ids[second_comp_op_key] as usize;
        let line = span_id + 1;
        let (start, end) = self.intervals[second_comp_op_key].get();


        let issue = ParserIssue::ComparisonOpChained;

        self.error.par_msg_data.push(
            ParserMsgData::new(
                issue.clone(),
                line,
                start,
                end,
                span_id
            )
        );

        issue
    }





    








    pub fn out_of_this_stmt(&mut self){
        self.eat();
        while !is_stmt(&self.peek()){
            if matches!(self.peek(), Token::Rbrace){
                self.eat();
                break;
            }
            self.eat();
        }


    }
    
    
}

fn is_stmt(tok : &Token) -> bool{
    matches!(tok,
        Token::EOF|
        Token::Rbrace|
        Token::Var |
        Token::If  |
        Token::Elif|
        Token::Else|
        Token::For |
        Token::While|
        Token::Ctn |
        Token::Brk |
        Token::Ret |
        Token::Print
    )
}

pub fn from_type_to_string(ty : &Type) -> String{
    let str = match ty {
        Type::i8  => "i8",
        Type::i16 => "i16",
        Type::i32 => "i32",
        Type::i64 => "i64",
        Type::i128=> "i128",
        Type::f32 | Type::f64 => "floating-point number",
        Type::bool => "bool",
        Type::void => "void",
        Type::phi  => "phi"
    };
    
    str.to_string()
}