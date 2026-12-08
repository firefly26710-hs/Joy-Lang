use crate::lexer::diagnostic::source::data::Error;
use crate::lexer::tokenizer::source::interval::Interval;
use crate::parser::center::par::Parser;
use crate::parser::tree::data::ast::{NodeIdx, NONE};
use crate::parser::tree::data::node::{Key, Node};
use crate::semantic::special_type::spc_ty::SpecialTypeCollector;
use crate::semantic::symbol::data::table::function_symbol::FunctionSymbol;
use crate::semantic::symbol::data::table::struct_symbol::StructSymbol;
use crate::semantic::symbol::data::table::variable_symbol::VariableSymbol;

pub struct Semantic{
    pub input     : String,
    pub nodes     : Vec<Node>,
    pub edges     : Vec<NodeIdx>,
    pub intervals : Vec<Interval>,
    pub v_symbol  : VariableSymbol,
    pub f_symbol  : FunctionSymbol,
    pub s_symbol  : StructSymbol,
    pub fn_name_key: Key,
    pub scope_id  : u32,
    pub error     : Error,
    
    
    pub loop_count: u8,
    pub cur_fn    : Key,
    pub cur_fn_id : i128,
    
}

impl Semantic{
    pub fn init(parser : Parser) -> Self{

        Self{
            input     : parser.input,
            nodes     : parser.ast.nodes,
            edges     : parser.ast.edges,
            intervals : parser.intervals, 
            v_symbol  : VariableSymbol::init(),
            f_symbol  : FunctionSymbol::init(),
            s_symbol  : StructSymbol::init(),
            fn_name_key: NONE,
            scope_id  : 0,
            error     : parser.error,
            loop_count: 0,
            cur_fn    : NONE,
            cur_fn_id : -1
        }
        
    }
}