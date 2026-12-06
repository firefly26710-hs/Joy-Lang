use inkwell::basic_block::BasicBlock;
use inkwell::builder::Builder;
use inkwell::context::Context;
use inkwell::module::Module;
use inkwell::types::{BasicMetadataTypeEnum, BasicTypeEnum, StructType};
use inkwell::values::{BasicMetadataValueEnum, BasicValueEnum, FunctionValue, PointerValue};
use crate::lexer::tokenizer::source::token::Token;
use crate::parser::tree::data::ast::{NodeIdx, NONE};
use crate::parser::tree::data::node::{Key, Node};
use crate::semantic::center::sema::Semantic;
use crate::semantic::symbol::data::btype::Type;

pub struct Codegen<'ctx> {
    pub context             : &'ctx Context,
    pub module              : Module<'ctx>,
    pub builder             : Builder<'ctx>,
    pub semantic            : Semantic,
    pub functions           : Vec<FunctionValue<'ctx>>,
    pub variables           : Vec<PointerValue<'ctx>>,

    pub param_types         : Vec<BasicMetadataTypeEnum<'ctx>>,
    pub call_param_types    : Vec<BasicMetadataValueEnum<'ctx>>,


    pub ctn_goto_block      : Vec<BasicBlock<'ctx>>,
    pub brk_goto_block      : Vec<BasicBlock<'ctx>>,
    pub cod_blocks          : Vec<BasicBlock<'ctx>>,
    pub body_blocks         : Vec<BasicBlock<'ctx>>,

    pub member_param_types  : Vec<BasicTypeEnum<'ctx>>,

    pub struct_key          : Key,
    pub curr_struct         : Option<StructType<'ctx>>,

    pub current_fn          : Option<FunctionValue<'ctx>>,
    pub cur_fn_key          : Key,
    pub ret_type            : Type
}

impl<'ctx> Codegen<'ctx>{
    pub fn init(context: &'ctx Context, semantic : Semantic) -> Self{
        let module = context.create_module("Joy IR");
        let builder= context.create_builder();

        Self{
            context,
            module,
            builder,
            semantic,
            functions : Vec::with_capacity(512),
            variables : Vec::with_capacity(64),

            ctn_goto_block : Vec::with_capacity(8),
            brk_goto_block : Vec::with_capacity(8),
            cod_blocks     : Vec::with_capacity(64),
            body_blocks    : Vec::with_capacity(64),


            param_types: Vec::with_capacity(16),
            call_param_types : Vec::with_capacity(16),


            //Struct Part
            struct_key : NONE,
            curr_struct : None,
            member_param_types  : Vec::with_capacity(16),

            current_fn : None,
            cur_fn_key : NONE,
            ret_type   : Type::void
        }
    }

    pub fn compile(&mut self){
        let programs_node = self.semantic.nodes.last().unwrap();
        let (start, end) = programs_node.usize_get();

        let len = self.semantic.edges[start..=end].len();
        for i in 0..len{
            let edges = &self.semantic.edges[start..=end];
            let tok = &self.semantic.nodes[edges[i] as usize].token;
            match tok{
                Token::FuncKw => self.build_function(self.semantic.edges[start..=end][i], false, None),
                Token::StructKw=> self.build_struct(self.semantic.edges[start..=end][i]),
                _ => unreachable!()
            }
        }

        for i in 0..len {
            let edges = &self.semantic.edges[start..=end];
            let tok = &self.semantic.nodes[edges[i] as usize].token;
            match tok {
                Token::FuncKw => self.compile_function(self.semantic.edges[start..=end][i], false),
                Token::StructKw => self.compile_struct(self.semantic.edges[start..=end][i]),
                _ => unreachable!()
            }
        }

    }

    pub fn get_edge_slice(&self, start : u32, end : u32) -> &[NodeIdx]{
        &self.semantic.edges[start as usize..=end as usize]
    }
    
    
    pub fn get_str_interval(&self, key : Key) -> (u32, u32){
        let interval = &self.semantic.intervals[key as usize];
        (interval.start, interval.end)
    }

    pub fn get_node(&self, idx : NodeIdx) -> &Node{

        &self.semantic.nodes[idx as usize]
    }






}


