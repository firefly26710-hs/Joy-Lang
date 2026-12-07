use crate::lexer::tokenizer::source::token::Token;
use crate::llvm::codegen::Codegen;
use crate::parser::tree::data::ast::NodeIdx;

impl<'ctx> Codegen<'ctx>{
    pub fn build_struct(&mut self, struct_idx : NodeIdx){
        let (a_start, a_end) = self.semantic.nodes[struct_idx as usize].usize_get();

        let name_idx = self.semantic.edges[a_start..=a_end][0];
        let name_key = self.semantic.nodes[name_idx as usize].key;
        let (b_start, b_end) = self.semantic.intervals[name_key as usize].get();
        let name_str = &self.semantic.input[b_start..b_end];
        let struct_type = self.context.opaque_struct_type(name_str);
        self.struct_types.push(struct_type);


        let len = self.semantic.edges[a_start..=a_end].len() - 1;
        for i in 0..len{
            let edges = &self.semantic.edges[a_start..=a_end];
            let tok = &self.semantic.nodes[edges[1 + i] as usize].token;
            match tok{
                Token::Ident => {
                    let m_type_idx = edges[(1 + i) + 1];
                    let m_type_key = self.semantic.nodes[m_type_idx as usize].key;
                    let m_type = &self.semantic.trans_to_st_type(m_type_key);
                    let type_context  = self.get_type_context(m_type);
                    self.member_param_types.push(type_context);
                },
                Token::FuncKw=> {
                    self.in_struct = true;
                    self.struct_name_range = Some([b_start, b_end]);
                    self.build_function(edges[1 + i]);
                    self.in_struct = false;
                },

                _ => continue
            }
        }

        struct_type.set_body(&self.member_param_types, false);
        self.member_param_types.clear();


    }

    pub fn compile_struct(&mut self, struct_idx : u32){
        let (start, end) = self.semantic.nodes[struct_idx as usize].usize_get();
        let edges =&self.semantic.edges[start..=end];
        let len = edges.len();

        for i in 0..len{
            let tok = &self.semantic.nodes[self.semantic.edges[start..=end][i] as usize].token;
            if tok != &Token::FuncKw{continue}
            self.struct_key = self.semantic.nodes[self.semantic.edges[start..=end][0] as usize].key;
            self.in_struct = true;
            self.compile_function(self.semantic.edges[start..=end][i]);
            self.in_struct = false;
        }

    }
}