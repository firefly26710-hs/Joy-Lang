use crate::lexer::tokenizer::source::token::Token;
use crate::parser::center::par::Parser;
use crate::parser::tree::data::ast::{NONE, NodeIdx};

impl Parser{
    pub fn parse_scope(&mut self, expected_depth: usize) -> NodeIdx{
        let scope_new_start = self.stmt.scope_recorder.len();
        if self.mismatch_tok(&Token::Lbrace) && !is_stmt(self.peek()){ self.eat();}

        while !matches!(self.peek(),  | Token::Rbrace){

             let stmt_idx = self.matches_stmts(expected_depth);
            self.stmt.scope_recorder.push(stmt_idx);

             if stmt_idx == NONE{
                 while !is_stmt(self.peek()) || !matches!(self.peek(), Token::EOF | Token::Fn){
                     self.eat();
                 }
             }
        }
        if dbg!(self.stmt.scope_recorder[scope_new_start..].len() == 0 && self.peek() == &Token::Rbrace){
            self.stmt.scope_recorder.push(NONE);
        }

        let actual_depth = self.stmt.lbrace_stack.len();
        dbg!(expected_depth, actual_depth);
        if expected_depth == actual_depth {
           self.ast.edges.push(NONE);
        }

        let edge_start  = self.ast.edge_start();
        dbg!(&self.ast.edges[scope_new_start..]);
        self.ast.edges.extend(self.stmt.scope_recorder.drain(scope_new_start..));
        let edge_end  = self.ast.edge_end();
        let idx =  self.push_node(Token::Scope, NONE, edge_start, edge_end);
        if self.unclosed_delimiter() { return idx; }
        idx

    }

    fn matches_stmts(&mut self, expected_depth : usize) -> NodeIdx{
        match self.peek(){
            Token::Var => self.parse_var(),
            Token::If     => self.parse_if(expected_depth),
            Token::For    => self.parse_for(expected_depth),
            Token::While  => self.parse_while(expected_depth),
            Token::Ident  => self.ident_branch(),
            Token::Ret    => self.parse_ret(),
            Token::Brk   => self.parse_break(),
            Token::Ctn   => self.parse_ctn(),
            Token::Print => self.parse_print(),
            Token::Lbrace=> self.parse_scope(expected_depth + 1),
            Token::Fn    => self.parse_function(),
            Token::Rbrace => NONE,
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