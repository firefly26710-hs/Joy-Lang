use crate::lexer::tokenizer::source::token::Token;
use crate::parser::tree::data::ast::{NodeIdx, NONE};
use crate::parser::tree::data::node::Key;
use crate::semantic::center::sema::Semantic;
use crate::semantic::symbol::data::typ::Type;
use crate::semantic::symbol::StType::StType;

impl Semantic{
    pub fn analyze_ret(&mut self, ret_idx : usize, depth : u8){
        let node = &self.nodes[ret_idx];
        let(start, end) = node.usize_get();
        let edge = &self.edges[start..=end];
        let ret_type = self.look_up_ret_type(self.cur_fn);

        let expr_idx = edge[1];


        match (ret_type, expr_idx){
            (StType::BType(Type::void), NONE) => {
                return;
            },
            (StType::BType(Type::void), expr_idx) if expr_idx == NONE => {
                let expr_type = self
                    .type_check(&StType::BType(Type::void), expr_idx,  depth)
                    .as_st_type();
                self.error_void_but_expr(expr_idx, &expr_type);
            },
            (any, expr_idx) if !matches!(any, StType::BType(Type::void))&& expr_idx == NONE => {
                let ret_key = self.nodes[edge[0] as usize].key;
                self.error_no_void_no_expr(ret_key, &any.clone());
            },
            (any, expr_idx) => {
                self.type_check(&any.clone(), expr_idx,  depth);
            }
        }


    }

    pub fn is_last_type_ret(&self, scope_idx: NodeIdx) -> bool{
        let (start, end) = self.nodes[scope_idx as usize].usize_get();
        let last_stmt_idx = *self.edges[start..=end].last().unwrap();
        if last_stmt_idx == NONE{
            return false;
        }
        let tok = &self.nodes[last_stmt_idx as usize].token;
        if tok == &Token::RetKw{
            true
        }else{
            false
        }
    }

    pub fn is_branch_type_ret(&self, scope_idx : NodeIdx) -> bool{
        let (a_start, a_end) = self.nodes[scope_idx as usize].usize_get();
        let len = self.edges[a_start..=a_end].len();
        for i in 0..len{
            let kw_idx = self.edges[a_start..=a_end][i];
            if kw_idx == NONE{continue};
            let tok = &self.nodes[kw_idx as usize].token;
            if tok == &Token::IfKw{
                let (b_start, b_end) = self.nodes[kw_idx as usize].usize_get();
                let b_len = self.edges[b_start..=b_end].len();
                if self.edges[b_start..=b_end][b_len - 2] != NONE{
                    return false;
                }

                for j in 0..b_len / 2{
                    let scope_idx = self.edges[b_start..=b_end][1 + 2 * j];
                    if self.is_last_type_ret(scope_idx) || self.is_branch_type_ret(scope_idx){
                        return true;
                    }
                }

            }
        }

        false

    }
}