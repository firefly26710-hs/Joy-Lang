use crate::llvm::codegen::Codegen;
use crate::semantic::symbol::data::typ::Type;
use crate::semantic::symbol::st_type::StType;

impl<'ctx> Codegen<'ctx> {
    pub fn build_for_stmt(&mut self, start: usize, end: usize, depth: u8) {
        let edges = &self.semantic.edges[start..=end];

        let name_node = &self.semantic.nodes[edges[0] as usize];
        let start_expr = edges[1] as usize;
        let end_expr = edges[2] as usize;
        let step_expr = edges[3] as usize;
        let scope_idx = edges[4];

        let name_key = name_node.key as usize;
        let str_interval = &self.semantic.intervals[name_key];
        let str_s = str_interval.start as usize;
        let str_e = str_interval.end as usize;

        let i128_type = StType::BType(Type::i128);
        let s_number = self.build_expr(start_expr, &i128_type, depth);
        let e_number = self.build_expr(end_expr, &i128_type, depth);
        let step_number = self.build_expr(step_expr, &i128_type, depth);

        let i128_type = self.context.i128_type();
        let name_str = &self.semantic.input[str_s..str_e];
        let ident_alloc = self.builder.build_alloca(i128_type, name_str).unwrap();

        self.builder.build_store(ident_alloc, s_number).unwrap();

        let func = self.current_fn.unwrap();
        let cond_bb = self.context.append_basic_block(func, "for.cond");
        let body_bb = self.context.append_basic_block(func, "for.body");
        let step_bb = self.context.append_basic_block(func, "for.step");
        let end_bb = self.context.append_basic_block(func, "for.end");
        self.ctn_goto_block.push(step_bb);
        self.brk_goto_block.push(end_bb);

        self.builder.build_unconditional_branch(cond_bb).unwrap();

        //for.cond
        self.builder.position_at_end(cond_bb);
        let cur_ident_number = self
            .builder
            .build_load(i128_type, ident_alloc, name_str)
            .unwrap()
            .into_int_value();

        let end_number = e_number.into_int_value();

        let cond_bool = self
            .builder
            .build_int_compare(
                inkwell::IntPredicate::SLT,
                cur_ident_number,
                end_number,
                "is_loop_end",
            )
            .unwrap();

        self.builder
            .build_conditional_branch(cond_bool, body_bb, end_bb)
            .unwrap();

        //for.body

        self.builder.position_at_end(body_bb);
        self.build_scope(scope_idx, depth + 1);
        self.builder.build_unconditional_branch(step_bb).unwrap();

        //for.step
        self.builder.position_at_end(step_bb);
        let step_number = step_number.into_int_value();
        let next_ident_number = self
            .builder
            .build_int_add(cur_ident_number, step_number, "next_ident_number")
            .unwrap();

        self.builder
            .build_store(ident_alloc, next_ident_number)
            .unwrap();
        self.builder.build_unconditional_branch(cond_bb).unwrap();

        //for.end
        self.builder.position_at_end(end_bb);
    }

    pub fn build_while_stmt(&mut self, start: usize, end: usize, depth: u8) {
        let edges = &self.semantic.edges[start..=end];
        let func = self.current_fn.unwrap();

        let cond_idx = edges[0];
        let stmt_idx = edges[1];

        let cond_bb = self.context.append_basic_block(func, "while.cond");
        let body_bb = self.context.append_basic_block(func, "while.body");
        let end_bb = self.context.append_basic_block(func, "while.end");
        self.ctn_goto_block.push(cond_bb);
        self.brk_goto_block.push(end_bb);

        //while.cond
        let bool_type = StType::BType(Type::bool);
        self.builder.build_unconditional_branch(cond_bb).unwrap();
        self.builder.position_at_end(cond_bb);
        let cond_val = self
            .build_expr(cond_idx as usize, &bool_type, depth)
            .into_int_value();
        self.builder
            .build_conditional_branch(cond_val, body_bb, end_bb)
            .unwrap();

        //while.body
        self.builder.position_at_end(body_bb);
        self.build_scope(stmt_idx, depth + 1);
        self.builder.build_unconditional_branch(cond_bb).unwrap();

        //while.end
        self.builder.position_at_end(end_bb);
    }

    pub fn build_brk_stmt(&mut self) {
        let exit_bb = self.brk_goto_block.pop().unwrap();
        self.builder.build_unconditional_branch(exit_bb).unwrap();
    }
    pub fn build_ctn_stmt(&mut self) {
        let bb = self.ctn_goto_block.pop().unwrap();
        self.builder.build_unconditional_branch(bb).unwrap();
    }
}
