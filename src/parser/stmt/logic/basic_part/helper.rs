use crate::lexer::tokenizer::source::token::Token;
use crate::parser::center::par::Parser;
impl Parser {
    pub fn mismatch_tok(&mut self, expected_tok: &Token ) -> bool {
        let curr_tok = self.peek();
        let cur_key = self.current as usize;

        if curr_tok == expected_tok{
            if curr_tok == &Token::Lbrace{
                self.stmt.lbrace_stack.push(self.current);
            }
            self.eat();
            false
        }else{
            self.error_unexpected_token(expected_tok, cur_key);
            true
        }
    }

    pub fn mismatch_one_of_toks(&mut self, toks : [&Token ; 2]) -> bool{
        let curr_tok = self.peek();
        let cur_key = self.current as usize;

        if curr_tok == toks[0] || curr_tok == toks[1]{
            if curr_tok == &Token::Lbrace{
                self.stmt.lbrace_stack.push(self.current);
            }
            self.eat();
            false
        }else{
            self.error_unexpected_token(toks[0], cur_key);
            true
        }
    }

    

    pub fn unclosed_delimiter(&mut self) -> bool{
        let cur_tok = self.peek();

        if cur_tok == &Token::Rbrace{
            self.stmt.lbrace_stack.pop();
            self.eat();
            false
        }else{
            if self.stmt.lbrace_stack.is_empty(){
                false
            }else{
                dbg!(&self.stmt.lbrace_stack);
                let len = self.stmt.lbrace_stack.len();
                for _ in 0..len{
                    let key = self.stmt.lbrace_stack.pop();
                    self.error_unclosed_delimiter_token(key.unwrap())
                }
                true
            }
        }
    }

    pub fn out_this_wrong_stmt(&mut self){

    }


    pub fn peek(&self) -> &Token {
        &self.tokens[self.current as usize]
    }

    pub fn peek_next(&self) -> &Token{
        &self.tokens[(self.current + 1) as usize]

    }

    pub fn eat(&mut self) -> Token{
        let tok = self.tokens[(self.current) as usize].clone();
        self.current += 1;
        tok
    }


    pub fn current_line(&self) -> u32{
        if !self.current as usize ==  self.tokens.len() {
            self.error.span_ids[(self.current) as usize] + 1
        }else{
            self.error.span_ids[(self.current - 1) as usize] + 1
        }
    }

}

