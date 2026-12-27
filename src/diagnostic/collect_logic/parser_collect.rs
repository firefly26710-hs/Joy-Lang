use crate::lexer::tokenizer::source::token::Token;
use crate::parser::center::par::Parser;
use std::string::ToString;

pub(crate) const IGNORE: &str = "IGNORE";
impl Parser {
    pub fn error_unexpected_token(&mut self, correct_token: &Token, wrong_tok_key: usize) {
        self.error.has_error = true;

        let mut strings = Vec::new();
        strings.push(from_tok_to_string(correct_token).to_string());
        let out_of_bound = wrong_tok_key >= self.intervals.len();
        let interval = if out_of_bound {
            &self.intervals[wrong_tok_key - 1]
        } else {
            &self.intervals[wrong_tok_key]
        };
        let (start, end) = interval.get();
        strings.push(self.input[start..end].to_string());
        assert!(strings.len() > 0, "Vector len cannot 0");
        self.error
            .push_token_msg_data(wrong_tok_key, interval.clone(), strings, 0, 0);
    }

    pub fn error_unexpected_expression(&mut self, wrong_tok_key: usize) {
        self.error.has_error = true;

        let mut strings = Vec::new();

        let out_of_bound = wrong_tok_key >= self.intervals.len();
        let interval = if out_of_bound {
            &self.intervals[wrong_tok_key - 1]
        } else {
            &self.intervals[wrong_tok_key]
        };
        let (start, end) = interval.get();
        strings.push(self.input[start..end].to_string());
        assert!(strings.len() > 0, "Vector len cannot 0");
        self.error
            .push_token_msg_data(wrong_tok_key, interval.clone(), strings, 0, 1)
    }
    pub fn error_unclosed_delimiter_token(&mut self, wrong_start_key: usize) {
        self.error.has_error = true;

        let strings = Vec::new();
        let out_of_bound = wrong_start_key >= self.intervals.len();
        let interval = if out_of_bound {
            &self.intervals[wrong_start_key - 1]
        } else {
            &self.intervals[wrong_start_key - 1]
        };
        assert_eq!(strings.len(), 0);
        self.error
            .push_token_msg_data(wrong_start_key, interval.clone(), strings, 0, 2)
    }

    pub fn error_comparison_op_chained(&mut self, op_key: usize) {
        self.error.has_error = true;

        let strings = Vec::new();
        let out_of_bound = op_key >= self.intervals.len();
        let interval = if out_of_bound {
            &self.intervals[op_key - 1]
        } else {
            &self.intervals[op_key - 1]
        };
        assert_eq!(strings.len(), 0);
        self.error
            .push_token_msg_data(op_key, interval.clone(), strings, 0, 3)
    }
}
fn from_tok_to_string(tok: &Token) -> &str {
    match tok {
        Token::Var => "var",
        Token::For => "for",
        Token::While => "while",
        Token::In => "in",
        Token::Ctn => "continue",
        Token::Brk => "break",
        Token::If => "if",
        Token::Elif => "elif",
        Token::Else => "else",
        Token::LogicNot => "not",
        Token::LogicAnd => "and",
        Token::LogicOr => "or",
        Token::Fn => "fn",
        Token::Ret => "return",
        Token::True => "true",
        Token::False => "false",
        Token::Print => "print",

        Token::Add => "+",
        Token::AddEq => "+=",
        Token::Sub => "-",
        Token::SubEq => "-=",
        Token::Mul => "*",
        Token::MulEq => "*=",
        Token::Div => "/",
        Token::DivEq => "/=",
        Token::Mod => "%",
        Token::ModEq => "%=",
        Token::Eq => "=",
        Token::EqEq => "==",
        Token::Lparen => "(",
        Token::Rparen => ")",
        Token::Lbrace => "{",
        Token::Rbrace => "}",
        Token::Lbracket => "[",
        Token::Rbracket => "]",
        Token::Colon => ":",
        Token::Scolon => ";",
        Token::Comma => ",",
        Token::Vertical => "|",
        Token::Ident => "an identifier",
        Token::Type => "a Type",
        Token::Range => "..",
        _ => panic!("Expected Token : {:?}", tok),
    }
}
