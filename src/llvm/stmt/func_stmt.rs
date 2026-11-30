use inkwell::types::{BasicMetadataTypeEnum};
use crate::llvm::codegen::Codegen;
use inkwell::values::{BasicValueEnum, FunctionValue};
use crate::semantic::symbol::data::ty::Type;

impl<'ctx>Codegen<'ctx>{
    pub fn build_function(&mut self, func_idx : u32){
        let (a_start, a_end) = self.semantic.nodes[func_idx as usize].usize_get();

        let edges = &self.semantic.edges[a_start..=a_end];
        let name_node = &self.semantic.nodes[edges[0] as usize];

        let name_key = name_node.key;
        let (b_start, b_end) = self.semantic.intervals[name_key as usize].get();
        let name_str = &self.semantic.input[b_start..b_end];

        let has_param = edges.len() > 3;
        if has_param{
            let param_count = (edges.len() - 3) / 2;
            for i in 0..param_count{
                let type_key = self.semantic.nodes[edges[2 + 2 * i] as usize].key;
                let ty = &self.semantic.type_mapping(type_key);
                let type_context : BasicMetadataTypeEnum = match ty{
                    Type::i8   => self.context.i8_type().into(),
                    Type::i16  => self.context.i16_type().into(),
                    Type::i32  => self.context.i32_type().into(),
                    Type::i64  => self.context.i64_type().into(),
                    Type::i128 => self.context.i128_type().into(),
                    Type::bool => self.context.bool_type().into(),
                    Type::f64 => self.context.f64_type().into(),
                    Type::f32 => self.context.f32_type().into(),
                    _ => unreachable!()
                };
                self.param_types.push(type_context);
            }
        }

        //ret type
        let ret_type = self.semantic.look_up_ret_type(name_key);

        let fn_type = match ret_type {
            Type::i8 => self.context.i8_type().fn_type(&self.param_types, false),
            Type::i16 => self.context.i16_type().fn_type(&self.param_types, false),
            Type::i32 => self.context.i32_type().fn_type(&self.param_types, false),
            Type::i64 => self.context.i64_type().fn_type(&self.param_types, false),
            Type::i128 => self.context.i128_type().fn_type(&self.param_types, false),
            Type::f32 => self.context.f32_type().fn_type(&self.param_types, false),
            Type::f64 => self.context.f64_type().fn_type(&self.param_types, false),
            Type::bool => self.context.bool_type().fn_type(&self.param_types, false),
            Type::void => self.context.void_type().fn_type(&self.param_types, false),
            _ => unreachable!()
        };

        let func = self.module.add_function(name_str, fn_type, None);

        //creat function
        if has_param{
            let param_count = (edges.len() - 3) / 2;
            for i in 0..param_count{
                let param_key = self.semantic.nodes[edges[1 + 2 * i] as usize].key;
                let (start, end) = self.semantic.intervals[param_key as usize].get();
                let param_name_str = &self.semantic.input[start..end];
                func.get_nth_param(i as u32).unwrap().set_name(param_name_str);
            }
        }

        self.param_types.clear();
        self.functions.push(func);

    }

    pub fn compile_function(&mut self, func_idx : u32) {
        let func_node = &self.semantic.nodes[func_idx as usize];
        let (a_start, a_end) = func_node.usize_get();
        let edges = &self.semantic.edges[a_start..=a_end];

        let name_node = &self.semantic.nodes[edges[0] as usize];
        let name_key = name_node.key;
        let func = self.get_func_ptr(name_key);

        //create entry
        let entry = self.context.append_basic_block(func, "entry");
        self.builder.position_at_end(entry);
        //build param
        let has_param = edges.len() > 3;

        if has_param {
            let param_count = (edges.len() - 3) / 2;

            for i in 0..param_count {
                let param_name_key = self.semantic.nodes[edges[1 + 2 * i] as usize].key;
                let (start, end) = self.semantic.intervals[param_name_key as usize].get();
                let name_str = &self.semantic.input[start..end];

                let param_type_key = self.semantic.nodes[edges[2 + 2 * i] as usize].key;
                let param_type = &self.semantic.type_mapping(param_type_key);


                let param_value: BasicValueEnum<'ctx> = func.get_nth_param(i as u32).unwrap().into();
                let param_type = self.get_type_context(param_type);
                let alloc = self.builder.build_alloca(param_type, name_str).unwrap();
                self.builder.build_store(alloc, param_value).unwrap();
                self.variables.push(alloc);
            }
        }

        self.current_fn = Some(func);

        let scope_idx = *edges.last().unwrap();
        self.build_stmts(scope_idx, 1);

        if self.builder.get_insert_block().unwrap().get_terminator().is_none() {
            self.builder.build_return(None).unwrap();
        }
    }

    pub fn build_ret_stmt(&mut self ,start : usize, end : usize, depth : u8){
        let edges = &self.semantic.edges[start..=end];

        let func_name_idx = edges[1] as usize;
        let expr_idx = edges[2];

        let func_name_key = self.semantic.nodes[func_name_idx].key;
        let ret_type = self.semantic.look_up_ret_type(func_name_key);


        if ret_type == &Type::void{
            self.builder.build_return(None).unwrap();
            return;
        }

        let ret_type = self.get_type_context(ret_type);

        let expr = self.build_expr(expr_idx as usize, depth);
        let alloc = self.builder.build_alloca(ret_type, "RetVal").unwrap();
        self.builder.build_store(alloc, expr).unwrap();
        self.builder.build_return(Some(&alloc)).unwrap();

    }

    pub fn build_call_stmt(&mut self ,start : usize, end : usize, depth : u8){
        let edges = &self.semantic.edges[start..=end];
        let name_node = &self.semantic.nodes[edges[0] as usize];
        let name_key = name_node.key;
        let has_param = edges.len() > 1;
        if has_param{
            let param_count = (edges.len() - 1) / 2;


            let start = self.get_param_type_start(name_key);
            for i in 0..param_count{
                let expr_idx = self.semantic.edges[1 + i] as usize;
                let ty = &self.semantic.v_symbol.var_types[start + i];
                let ty_context = self.get_type_context(ty);
                let val = self.build_expr(expr_idx, depth);
                let alloc = self.builder
                    .build_alloca(ty_context, format!("param_{i}").as_str()).unwrap();
                self.builder.build_store(alloc, val).unwrap();
                self.call_param_types.push(val.into());
            }


        }

        let func = self.get_func_ptr(name_key);
        let str_interval = &self.semantic.intervals[name_key as usize];
        let str_s = str_interval.start as usize;
        let str_e = str_interval.end as usize;
        let name_str = &self.semantic.input[str_s..str_e];
        self.builder.build_call(func, &self.call_param_types, format!("function {name_str}").as_str()).unwrap();
        self.call_param_types.clear();
        
    }

    pub fn get_func_ptr(&self, key : u32) -> FunctionValue<'ctx> {
        for i in 0..self.semantic.f_symbol.func_keys.len() {
            let cur_key = self.semantic.f_symbol.func_keys[i];
            if self.semantic.matches_str(key, cur_key) {
                return self.functions[i];
            }
        }
        unreachable!()
    }

}
