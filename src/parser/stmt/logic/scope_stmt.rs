use crate::lexer::tokenizer::source::token::Token;
use crate::parser::center::par::Parser;
use crate::parser::tree::data::ast::{NONE, NodeIdx};

impl Parser{
    pub fn parse_scope(&mut self) -> NodeIdx{
        let current_scope_len = self.stmt.scope_recorder.len();
        if self.mismatch_tok(&Token::Lbrace){return NONE}
         'outer : while !matches!(self.peek(), Token::EOF) && !matches!(self.peek(), Token::Rbrace){
             let stmt_idx = self.matches_stmts();
            self.stmt.scope_recorder.push(stmt_idx);
             if stmt_idx == NONE{
                 while !matches!(self.peek(), Token::EOF) && !is_stmt(self.peek()){
                     if is_stmt(self.peek()){
                         break 'outer;
                     }
                     self.eat();
                 }
             }
        }
        if self.peek() == &Token::Rbrace{
            self.stmt.scope_recorder.push(NONE);
        }
        if self.unclosed_delimiter(){return NONE}
        let edge_start  = self.ast.edge_start();
        self.ast.edges.extend(self.stmt.scope_recorder.drain(current_scope_len..));
        let edge_end  = self.ast.edge_end();

         self.push_node(Token::Scope, NONE, edge_start, (edge_end - edge_start) as u16)
    }

    fn matches_stmts(&mut self) -> NodeIdx{
        match self.peek(){
            Token::Var => self.parse_var(),
            Token::If     => self.parse_if(),
            Token::For    => self.parse_for(),
            Token::While  => self.parse_while(),
            Token::Ident  => self.ident_branch(),
            Token::Ret    => self.parse_ret(),
            Token::Brk   => self.parse_break(),
            Token::Ctn   => self.parse_ctn(),
            Token::Print => self.parse_print(),
            Token::Lbrace=> self.parse_scope(),
            Token::Fn    => self.parse_function(),
            Token::EOF => NONE,
            _ => panic!("[Line {:?}] Find not exist statement {:?}", self.current_line(), self.peek())
        }
    }
}
fn is_stmt(peek : &Token) -> bool{
    matches!(peek,
        Token::Var|
        Token::If |
        Token::For|
        Token::While|
        Token::Ident|
        Token::Elif|
        Token::Else | 
        Token::Ret |
        Token::Brk | 
        Token::Ctn 
    )
}