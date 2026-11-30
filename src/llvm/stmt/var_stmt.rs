use inkwell::types::BasicTypeEnum;
use crate::llvm::codegen::Codegen;

impl<'ctx> Codegen<'ctx>{
    pub fn build_var_stmt(&mut self, start : usize, end : usize, depth : u8){
        let edges = &self.semantic.edges[start ..=end ];
        let name_idx = edges[0] as usize;
        let expr_idx = edges[2] as usize;

        let name_key = self.semantic.nodes[name_idx].key;
        let declared_type =& self.get_var_type(name_key, depth);

        //build expression
        let expr = self.build_expr(expr_idx, declared_type, depth);

        //get variable name
        let str_interval = &self.semantic.intervals[name_key as usize];
        let str_s = str_interval.start as usize;
        let str_e = str_interval.end as usize;
        let name_str = &self.semantic.input[str_s..str_e];


        let var_type : BasicTypeEnum<'ctx> = self.get_type_context(declared_type);
        //build alloc
        let alloc = self.builder.build_alloca(var_type, name_str).unwrap();
        self.builder.build_store(alloc, expr).unwrap();
        self.variables.push(alloc);
    }


}