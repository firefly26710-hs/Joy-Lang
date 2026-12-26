
#[derive(Debug, Clone, PartialEq)]
pub enum Issue{
    Par(ParserIssue),
    Fn(FunctionIssue),
    Sc(ScopeIssue),
    Ty(TypeIssue)
}



#[derive(Debug, Clone, PartialEq)]
pub enum LexerIssue {
    IllegalToken,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ParserIssue {
    UnExpectedToken {
        wrong_string: String,
        correct_string: String,
    },
    UnclosedDelimiter,
    UnExpectedExpr {
        wrong_string: String,
    },
    ComparisonOpChained,
}
#[derive(Debug, Clone, PartialEq)]
pub enum FunctionIssue {
    //MismatchRetType { ret_type: String, expr_type: String },
    RetVoidButFindExpr { expr_type: String },
    RetNotVoidButNoExpr { ret_type: String },
    DuplicateFunctionName { fn_string: String },
}

#[derive(Debug, Clone, PartialEq)]
pub enum ScopeIssue {
    VariableNotInScope { var_string: String },
    FunctionNotFound { unknown_fn_string: String },
    OutOfLoop { kw: String },
}

#[derive(Debug, Clone, PartialEq)]
pub enum TypeIssue {
    MismatchBetweenOpLiteral {
        op_string: String,
        correct_literal_type: String,
        error_literal_type: String,
    },
    MismatchBetweenLiteralOpLiteral {
        op_string: String,
        left_literal_type: String,
        right_literal_type: String,
    },
    LiteralOutOfRange {
        expected_type_string: String,
    },
    MismatchType {
        expected_type: String,
        actual_type: String,
    },
    UnaryMismatchType {
        unary_op: String,
        right_type: String,
    },
    ExpressionOutOfRange {
        expected_type_string: String,
    },
}
