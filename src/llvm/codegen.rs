use inkwell::basic_block::BasicBlock;
use inkwell::builder::Builder;
use inkwell::context::Context;
use inkwell::module::Module;
use inkwell::types::{BasicMetadataTypeEnum, BasicTypeEnum, StructType};
use inkwell::values::{BasicMetadataValueEnum, FunctionValue, PointerValue};
use crate::lexer::tokenizer::source::token::Token;
use crate::parser::tree::data::ast::{NodeIdx, NONE};
use crate::parser::tree::data::node::{Key, Node};
use crate::semantic::center::sema::Semantic;
use crate::semantic::symbol::data::typ::Type;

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
    pub struct_types        : Vec<StructType<'ctx>>,
    pub cur_struct_type     : Option<StructType<'ctx>>,
    pub struct_name_range   : Option<[usize ; 2]>,


    pub current_fn          : Option<FunctionValue<'ctx>>,
    pub cur_fn_key          : Key,
    pub scope_id            : u32
    //pub ret_type            : Type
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
            struct_key         : NONE,
            struct_types       : Vec::with_capacity(16),
            cur_struct_type    : None,
            member_param_types : Vec::with_capacity(16),

            //in_struct          : false,
            struct_name_range  : None,

            current_fn : None,
            cur_fn_key : NONE,
            scope_id   : 0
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
                Token::FuncKw => self.build_function(self.semantic.edges[start..=end][i]),
                Token::StructKw=> self.build_struct(self.semantic.edges[start..=end][i]),
                _ => unreachable!()
            }
        }
        let mut struct_count = 0;
        self.semantic.scope_id = 0;
        self.semantic.cur_fn = NONE;
        for i in 0..len {
            let edges = &self.semantic.edges[start..=end];
            let tok = &self.semantic.nodes[edges[i] as usize].token;
            match tok {
                Token::FuncKw => self.compile_function(self.semantic.edges[start..=end][i]),
                Token::StructKw =>{
                    self.cur_struct_type = Some(self.struct_types[struct_count]);
                    self.compile_struct(self.semantic.edges[start..=end][i]);
                    struct_count += 1;
                }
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


