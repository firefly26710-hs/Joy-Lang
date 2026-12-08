use inkwell::AddressSpace;
use inkwell::types::{BasicType, BasicTypeEnum};
use crate::llvm::codegen::Codegen;
use inkwell::values::{BasicValueEnum, FunctionValue};
use crate::parser::tree::data::node::Key;
use crate::semantic::symbol::data::typ::Type;
use crate::semantic::symbol::StType::StType;

impl<'ctx>Codegen<'ctx>{

    pub fn build_function(&mut self, func_idx : u32){
        let (a_start, a_end) = self.semantic.nodes[func_idx as usize].usize_get();

        let edges = &self.semantic.edges[a_start..=a_end];
        let name_node = &self.semantic.nodes[edges[0] as usize];

        let name_key = name_node.key;
        let (b_start, b_end) = self.semantic.intervals[name_key as usize].get();
        let name_str = &self.semantic.input[b_start..b_end];

        //creat function

        if self.in_struct{
            let ptr_t = self.context.ptr_type(inkwell::AddressSpace::default());
            self.param_types.push(ptr_t.into());

        }

        let has_param = edges.len() > 3;
        if has_param{
            let param_count = (edges.len() - 3) / 2;
            for i in 0..param_count{
                let type_key = self.semantic.nodes[edges[2 + 2 * i] as usize].key;
                let ty = &self.semantic.trans_to_st_type(type_key);
                let type_context  = self.get_type_context(ty).into();
                self.param_types.push(type_context);
            }
        }

        //ret type
        let ret_type = self.semantic.look_up_ret_type(name_key);


        //let fn_entry = ret_type.fn_type(&self.param_types, false);
        let fn_entry = match ret_type {
            StType::BType(ty) => match ty{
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
            },
            StType::SType(key) => self
                .context
                .ptr_type(AddressSpace::default())
                .fn_type(&self.param_types, false)

        };

        let func = if self.in_struct{
            let range = self.struct_name_range.unwrap();
            let struct_name = &self.semantic.input[range[0]..range[1]];
            let name = format!("{struct_name}_{name_str}");
            self.module.add_function(name.as_str(), fn_entry, None)
        }else{
            self.module.add_function(name_str, fn_entry, None)
        };

        let mut offset = 0;
        if self.in_struct {
            func.get_nth_param(0).unwrap().set_name("self");
            offset = 1;
        }

        if has_param{
            let param_count = (edges.len() - 3) / 2;
            for i in 0..param_count{
                let param_key = self.semantic.nodes[edges[1 + 2 * i] as usize].key;
                let (start, end) = self.semantic.intervals[param_key as usize].get();
                let param_name_str = &self.semantic.input[start..end];
                func.get_nth_param((offset + i) as u32).unwrap().set_name(param_name_str);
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
        self.cur_fn_key = name_key;
        let func = self.get_func_ptr(name_key);

        //create entry
        let entry = self.context.append_basic_block(func, "entry");
        self.builder.position_at_end(entry);
        //build param
        let mut offset  = 0;
        if self.in_struct {
            let self_value = func.get_nth_param(0).unwrap();
            let ptr_type = self.context.ptr_type(AddressSpace::default());
            let self_slot = self.builder.build_alloca(ptr_type, "self").unwrap();
            self.builder.build_store(self_slot, self_value).unwrap();
            offset = 1;
        }


        let has_param = edges.len() > 3;

        if has_param {
            let param_count = (edges.len() - 3) / 2;

            for i in 0..param_count {
                let param_name_key = self.semantic.nodes[edges[1 + 2 * i] as usize].key;
                let (start, end) = self.semantic.intervals[param_name_key as usize].get();
                let name_str = &self.semantic.input[start..end];

                let param_type_key = self.semantic.nodes[edges[2 + 2 * i] as usize].key;
                let param_type = &self.semantic.trans_to_st_type(param_type_key);


                let param_value: BasicValueEnum<'ctx> = func.get_nth_param((offset + i) as u32).unwrap().into();
                let param_type = self.get_type_context(param_type);
                let alloc = self.builder.build_alloca(param_type, name_str).unwrap();
                self.variables.push(alloc);
                self.builder.build_store(alloc, param_value).unwrap();
            }
        }

        self.current_fn = Some(func);

        let scope_idx = *edges.last().unwrap();
        let depth = if self.in_struct{2}else{1};
        self.build_scope(scope_idx, depth);

        if self.builder.get_insert_block().unwrap().get_terminator().is_none() {
            self.builder.build_return(None).unwrap();
        }
    }

    pub fn build_ret_stmt(&mut self ,start : usize, end : usize, depth : u8){
        let edges = &self.semantic.edges[start..=end];

        let expr_idx = edges[1];

        let ret_type = self.semantic.look_up_ret_type(self.cur_fn_key);


        if matches!(ret_type, StType::BType(Type::void)){
            self.builder.build_return(None).unwrap();
            return;
        }


        let expr = self.build_expr(expr_idx as usize, &ret_type.clone(), depth);

        self.builder.build_return(Some(&expr)).unwrap();

    }

    pub fn build_call_stmt(&mut self ,start : usize, end : usize, depth : u8){
        let edges = &self.semantic.edges[start..=end];
        let name_node = &self.semantic.nodes[edges[0] as usize];
        let name_key = name_node.key;
        let has_param = edges.len() > 1;
        if has_param{
            let param_count = edges.len() - 1;
            let b_start = self.get_param_type_start(name_key);
            for i in 0..param_count{
                let expr_idx = self.semantic.edges[start..=end][1 + i] as usize;
                let ty = &self.semantic.v_symbol.var_types[b_start + i].as_st_type();
                let val = self.build_expr(expr_idx, &ty.clone(), depth);
                self.call_param_types.push(val.into());
            }


        }

        let func = self.get_func_ptr(name_key);
        let (a_start, a_end) = self.semantic.intervals[name_key as usize].get();

        let name_str = &self.semantic.input[a_start..a_end];
        self.builder.build_call(func, &self.call_param_types, format!("function {name_str}").as_str()).unwrap();
        self.call_param_types.clear();
        
    }

    pub fn build_fn_call(&mut self, start : u32, end : u32, depth : u8) -> BasicValueEnum<'ctx>{
        let edges = &self.semantic.edges[start as usize..=end as usize];
        let name_node = &self.semantic.nodes[edges[0] as usize];
        let name_key = name_node.key;
        let has_param = edges.len() > 1;
        if has_param{
            let param_count = edges.len() - 1;
            let b_start = self.get_param_type_start(name_key);
            for i in 0..param_count{
                let expr_idx = self.semantic.edges[start as usize..=end as usize][1 + i] as usize;
                let ty = &self.semantic.v_symbol.var_types[b_start + i].as_st_type();
                let val = self.build_expr(expr_idx, &ty.clone(), depth);
                self.call_param_types.push(val.into());
            }


        }

        let func = self.get_func_ptr(name_key);
        let (a_start, a_end) = self.semantic.intervals[name_key as usize].get();

        let name_str = &self.semantic.input[a_start..a_end];
        let func_call_val = self.builder.build_call(func, &self.call_param_types, format!("function {name_str}").as_str()).unwrap();
        self.call_param_types.clear();
        func_call_val.try_as_basic_value().unwrap_basic()
    }

    pub fn build_print_stmt(&mut self, start: usize, end: usize, depth : u8){
        let print_func = match self.module.get_function("printf") {
            Some(func) => func,
            None => {
                let i32_type = self.context.i32_type();
                let i8_ptr_type = self.context.ptr_type(inkwell::AddressSpace::default());
                let print_type = i32_type.fn_type(&[i8_ptr_type.into()], true);
                self.module.add_function("printf", print_type, None)
            }
        };

        let edges = &self.semantic.edges[start..=end];
        let type_idx = edges[0];
        let expr_idx = edges[1];

        let key = self.get_node(type_idx).key;
        let ty= &self.semantic.trans_to_st_type(key);

        let format = match ty{
            StType::BType(ty) => match ty{
                Type::i8  | Type::i16 | Type::i32 |
                Type::i64 | Type::i128| Type::bool=> "%d",
                Type::f32 | Type::f64     => "%f",
                _ => unreachable!()
            },
            StType::SType(key) => todo!(),
            _ => unreachable!()
        };

        let expr_val = self.build_expr(expr_idx as usize, ty, depth);
        let format_str = self.builder.build_global_string_ptr(
            format, "print_fmt"
        ).unwrap();
        self.builder.build_call(
            print_func,
            &[
                format_str.as_pointer_value().into(),
                expr_val.into()
            ],
            "print_call"
        ).unwrap();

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
