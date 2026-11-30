use crate::lexer::diagnostic::source::data::Error;
use crate::lexer::tokenizer::source::interval::Interval;
use crate::parser::center::par::Parser;
use crate::parser::tree::data::ast::NodeIdx;
use crate::parser::tree::data::node::Node;
use crate::semantic::symbol::data::function_symbol::FunctionSymbol;
use crate::semantic::symbol::data::variable_symbol::VariableSymbol;

pub struct Semantic{
    pub input     : String,
    pub nodes     : Vec<Node>,
    pub edges     : Vec<NodeIdx>,
    pub intervals : Vec<Interval>,
    pub v_symbol  : VariableSymbol,
    pub f_symbol  : FunctionSymbol,
    pub error     : Error,

    pub loop_count   : u8,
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
            error     : parser.error,
            loop_count: 0,
        }
        
    }
}