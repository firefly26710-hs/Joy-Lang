use std::fmt::format;
use crate::lexer::tokenizer::source::token::Token;
use crate::llvm::codegen::Codegen;
use crate::parser::tree::data::ast::NodeIdx;
use crate::parser::tree::data::node::Key;
use crate::semantic::symbol::st_type::StType;
use inkwell::values::BasicValueEnum;

impl<'ctx> Codegen<'ctx> {
    pub fn build_struct(&mut self, struct_idx: NodeIdx) {
        let (a_start, a_end) = self.semantic.nodes[struct_idx as usize].usize_get();

        let name_idx = self.semantic.edges[a_start..=a_end][0];
        let name_key = self.semantic.nodes[name_idx as usize].key;
        let (b_start, b_end) = self.semantic.intervals[name_key as usize].get();
        let name_str = &self.semantic.input[b_start..b_end];
        let struct_type = self.context.opaque_struct_type(name_str);
        self.struct_types.push(struct_type);

        let len = self.semantic.edges[a_start..=a_end].len() - 1;
        for i in 0..len {
            let edges = &self.semantic.edges[a_start..=a_end];
            let tok = &self.semantic.nodes[edges[1 + i] as usize].token;
            match tok {
                Token::Ident => {
                    let m_type_idx = edges[(1 + i) + 1];
                    let m_type_key = self.semantic.nodes[m_type_idx as usize].key;
                    let m_type = &self.semantic.trans_to_st_type(m_type_key);
                    let type_context = self.get_type_context(m_type);
                    self.member_param_types.push(type_context);
                }
                // Token::FuncKw=> {
                //     self.struct_name_range = Some([b_start, b_end]);
                //     self.build_function(edges[1 + i]);
                // },
                _ => continue,
            }
        }

        struct_type.set_body(&self.member_param_types, false);
        self.member_param_types.clear();
    }

    pub fn compile_struct(&mut self, struct_idx: u32) {
        let (start, end) = self.semantic.nodes[struct_idx as usize].usize_get();
        let edges = &self.semantic.edges[start..=end];
        let len = edges.len();

        for i in 0..len {
            let tok = &self.semantic.nodes[self.semantic.edges[start..=end][i] as usize].token;
            if tok != &Token::FuncKw {
                continue;
            }
            self.struct_key = self.semantic.nodes[self.semantic.edges[start..=end][0] as usize].key;
            self.compile_function(self.semantic.edges[start..=end][i]);
        }
    }

    pub fn build_struct_call(
        &mut self,
        start: u32,
        end: u32,
        depth: u8,
    ) -> (BasicValueEnum<'ctx>, Option<Key>) {
        let name_idx = self.semantic.edges[start as usize..=end as usize][0] as usize;
        let name_key = self.semantic.nodes[name_idx].key;

        let (a_start, a_end) = self.semantic.intervals[name_key as usize].get();
        let struct_name = &self.semantic.input[a_start..a_end];
        let struct_type = self.context.get_struct_type(struct_name).unwrap();

        let instance_ptr = self
            .builder
            .build_alloca(struct_type, format!("{struct_name}.ins").as_str())
            .unwrap();

        let has_member = self.semantic.edges[start as usize..=end as usize].len() > 1;
        if has_member {
            let struct_idx = self.get_struct_index(name_key);
            let (m_start, m_end) = self.semantic.s_symbol.range[struct_idx].get();
            let member_count = self.semantic.s_symbol.m_names[m_start..m_end].len() / 2;

            for i in 0..member_count {
                let edges = &self.semantic.edges[start as usize..=end as usize];
                let ty = self.semantic.s_symbol.m_types[m_start..m_end][i];

                let field_expr_idx = edges[(1 + 2 * i) + 1];
                let expr = self.build_expr(field_expr_idx as usize, &ty, depth);

                let member_ptr = self
                    .builder
                    .build_struct_gep(struct_type, instance_ptr, i as u32, "member.ptr")
                    .unwrap();
                self.builder.build_store(member_ptr, expr).unwrap();
            }
        }
        (instance_ptr.into(), Some(name_key))
    }

    pub fn build_struct_member_take(
        &mut self,
        lhs: BasicValueEnum<'ctx>,
        lhs_idx: usize,
        rhs_idx: usize,
        struct_key: Option<Key>,
        depth: u8,
    ) -> (BasicValueEnum<'ctx>, Option<Key>) {
        let inst_ptr = lhs.into_pointer_value();
        let struct_key = match struct_key {
            Some(key) => key,
            None => self.get_struct_key(lhs_idx, depth),
        };
        let (s_start, s_end) = self.semantic.intervals[struct_key as usize].get();
        let struct_name = &self.semantic.input[s_start..s_end];
        let struct_type = self.context.get_struct_type(struct_name).unwrap();
        let struct_idx = self.get_struct_index(struct_key);
        let member_key = self.semantic.nodes[rhs_idx].key;
        let (m_start, m_end) = self.semantic.s_symbol.range[struct_idx].get();
        let len = self.semantic.s_symbol.m_names[m_start..m_end].len();
        for i in 0..len {
            let cur_m_key = self.semantic.s_symbol.m_names[m_start..m_end][i];
            if self.semantic.matches_str(member_key, cur_m_key) {
                let member_ptr = self
                    .builder
                    .build_struct_gep(struct_type, inst_ptr, i as u32, "member_ptr")
                    .unwrap();
                let st_type = self.semantic.s_symbol.m_types[m_start..m_end][i];
                let type_context = self.get_type_context(&st_type);
                return match st_type {
                    StType::BType(_) => (
                        self.builder
                            .build_load(type_context, member_ptr, "member_val")
                            .unwrap(),
                        Some(struct_key),
                    ),
                    StType::SType(k) => (
                        self.builder
                            .build_load(type_context, member_ptr, "member_val")
                            .unwrap(),
                        Some(k),
                    ),
                };
            }
        }

        unreachable!()
    }

    // pub fn build_struct_fn_call(&mut self, lhs : BasicValueEnum<'ctx>, struct_key : Option<Key>, rhs_idx : usize, depth : u8) -> (BasicValueEnum<'ctx>, Option<Key>){
    //     let self_ptr = lhs.into_pointer_value();
    //     self.call_param_types.push(self_ptr.into());
    //     let(e_start, e_end) = self.semantic.nodes[rhs_idx].usize_get();
    //
    //     let edges = &self.semantic.edges[e_start..=e_end];
    //     let func_name_key = self.semantic.nodes[edges[0] as usize].key;
    //     let has_param = edges.len() > 1;
    //     if has_param{
    //         let param_count = edges.len() - 1;
    //         let b_start = self.get_param_type_start(func_name_key);
    //         for i in 0..param_count{
    //             let expr_idx = self.semantic.edges[e_start..=e_end][1 + i] as usize;
    //             let ty = &self.semantic.v_symbol.var_types[b_start + i].as_st_type();
    //             let val = self.build_expr(expr_idx, &ty.clone(), depth);
    //             self.call_param_types.push(val.into());
    //         }
    //     }
    //     let func = self.get_func_ptr(func_name_key);
    //     let (a_start, a_end) = self.semantic.intervals[func_name_key as usize].get();
    //     let name_str = &self.semantic.input[a_start..a_end];
    //     let func_call_val = self.builder.build_call(func, &self.call_param_types, format!("function.{name_str}").as_str()).unwrap();
    //     self.call_param_types.clear();
    //     (func_call_val.try_as_basic_value().unwrap_basic(), struct_key)
    //
    // }

    pub fn get_var_key(&self, idx: usize) -> Key {
        let tok = &self.semantic.nodes[idx].token;
        match tok {
            Token::Dot => {
                let (start, end) = self.semantic.nodes[idx].usize_get();
                let edges = &self.semantic.edges[start..=end];
                let r_idx = edges[1] as usize;
                self.get_var_key(r_idx)
            }
            Token::Ident => self.semantic.nodes[idx].key,
            _ => unreachable!(),
        }
    }

    pub fn get_struct_key(&mut self, lhs_idx: usize, depth: u8) -> Key {
        let tok = &self.semantic.nodes[lhs_idx].token;
        match tok {
            Token::Ident => {
                let key = self.semantic.nodes[lhs_idx].key;
                let var_type = self.get_var_type(key, depth);
                let name_key = match var_type {
                    StType::SType(key) => key,
                    _ => unreachable!(),
                };

                name_key
            }
            Token::StructCallKw => {
                let (start, end) = self.semantic.nodes[lhs_idx].usize_get();
                let edges = &self.semantic.edges[start..=end];
                self.semantic.nodes[edges[0] as usize].key
            }
            Token::Dot => {
                let (start, end) = self.semantic.nodes[lhs_idx].usize_get();
                let lhs_idx = self.semantic.edges[start..=end][0] as usize;
                self.get_struct_key(lhs_idx, depth)
            }
            _ => unreachable!(),
        }
    }
}
