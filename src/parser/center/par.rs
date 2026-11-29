use crate::lexer::center::lex::Lexer;
use crate::lexer::diagnostic::source::data::Error;
use crate::lexer::tokenizer::source::interval::Interval;
use crate::lexer::tokenizer::source::token::Token;
use crate::parser::stmt::data::stmt_data::Stmt;
use crate::parser::tree::data::ast::{AST, NONE};
use crate::parser::tree::data::node::Key;

pub struct Parser{
    pub input : String,
    pub ast : AST,
    pub intervals : Vec<Interval>,
    pub tokens : Vec<Token>,
    pub stmt  : Stmt,
    pub current : Key,
    pub curr_func_key : Key,
    pub error: Error

}

impl Parser{
    pub fn init(lexer : Lexer) -> Self{

        Self{
            input : lexer.tokenizer.input,
            tokens : lexer.tokenizer.tokens,
            intervals : lexer.tokenizer.intervals,
            ast   : AST::init(),
            stmt  : Stmt::init(),
            current : 0,
            curr_func_key : 0,
            error : lexer.error
        }
    }

    

    



    
   





   


    



}




