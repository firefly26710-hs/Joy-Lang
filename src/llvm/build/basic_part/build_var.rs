use crate::lexer::tokenizer::source::token::Token;
use crate::llvm::codegen::Codegen;
use inkwell::types::BasicTypeEnum;
use inkwell::values::BasicValueEnum;

impl<'ctx> Codegen<'ctx> {
    pub fn build_var_stmt(&mut self, start: usize, end: usize, depth: u8) {
        let edges = &self.semantic.edges[start..=end];
        let name_idx = edges[0] as usize;
        let expr_idx = edges[2] as usize;

        let name_key = self.semantic.nodes[name_idx].key;
        let declared_type = &self.get_var_type(name_key, depth);

        //build expression
        let expr = self.build_expr(expr_idx, declared_type, depth);

        //get variable name
        let str_interval = &self.semantic.intervals[name_key as usize];
        let str_s = str_interval.start as usize;
        let str_e = str_interval.end as usize;
        let name_str = &self.semantic.input[str_s..str_e];

        let var_type: BasicTypeEnum<'ctx> = self.get_type_context(declared_type);
        //build alloc
        let alloc = self.builder.build_alloca(var_type, name_str).unwrap();
        self.builder.build_store(alloc, expr).unwrap();
        self.variables.push(alloc);
    }

    pub fn build_update_data(&mut self, start: usize, end: usize, depth: u8) {
        let edges = &self.semantic.edges[start..=end];
        let name_node = &self.semantic.nodes[edges[0] as usize];
        let expr_idx = edges[2] as usize;

        let key = name_node.key;
        let (s_start, s_end) = self.get_str_interval(key);

        let var_ptr = self.get_var_ptr(key, depth);
        let ty = &self.get_var_type(key, depth);

        let ty_context = self.get_type_context(ty);

        let name_str = &self.semantic.input[s_start as usize..s_end as usize];
        let prev_val = self
            .builder
            .build_load(ty_context, var_ptr, name_str)
            .unwrap();
        let rhs_val = self.build_expr(expr_idx, ty, depth);

        let op_tok = &self.semantic.nodes[self.semantic.edges[start..=end][1] as usize].token;
        if matches!(op_tok.clone(), Token::Eq) {
            self.builder.build_store(var_ptr, rhs_val).unwrap();
            return;
        }

        let new_val: BasicValueEnum = match (prev_val, rhs_val) {
            (BasicValueEnum::IntValue(l), BasicValueEnum::IntValue(r)) => match op_tok {
                Token::AddEq => self.builder.build_int_add(l, r, "add_tmp").unwrap().into(),
                Token::SubEq => self.builder.build_int_sub(l, r, "sub_tmp").unwrap().into(),
                Token::MulEq => self.builder.build_int_mul(l, r, "mul_tmp").unwrap().into(),
                Token::DivEq => self
                    .builder
                    .build_int_signed_div(l, r, "div_tmp")
                    .unwrap()
                    .into(),
                Token::ModEq => self
                    .builder
                    .build_int_signed_rem(l, r, "rem_tmp")
                    .unwrap()
                    .into(),
                _ => panic!("Expected Op : {:?}", op_tok),
            },
            (BasicValueEnum::FloatValue(l), BasicValueEnum::FloatValue(r)) => match op_tok {
                Token::AddEq => self
                    .builder
                    .build_float_add(l, r, "add_tmp")
                    .unwrap()
                    .into(),
                Token::SubEq => self
                    .builder
                    .build_float_sub(l, r, "sub_tmp")
                    .unwrap()
                    .into(),
                Token::MulEq => self
                    .builder
                    .build_float_mul(l, r, "mul_tmp")
                    .unwrap()
                    .into(),
                Token::DivEq => self
                    .builder
                    .build_float_div(l, r, "div_tmp")
                    .unwrap()
                    .into(),
                Token::ModEq => self
                    .builder
                    .build_float_rem(l, r, "rem_tmp")
                    .unwrap()
                    .into(),
                _ => panic!("Expected Op : {:?}", op_tok),
            },
            _ => unreachable!(),
        };

        self.builder.build_store(var_ptr, new_val).unwrap();
    }
}
