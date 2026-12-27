#[derive(Debug, Clone, PartialEq)]
pub enum Issue {
    Par(ParserIssue),
    Fn(FunctionIssue),
    Sc(ScopeIssue),
    Ty(TypeIssue),
    St(StructIssue),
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
    RetVoidButFindExpr {
        expr_type: String,
    },
    RetNotVoidButNoExpr {
        ret_type: String,
    },
    DuplicateFunctionName {
        fn_name: String,
    },
    WrongArgcNumber {
        corr_number: String,
        found_number: String,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub enum ScopeIssue {
    VariableNotInScope { var_name: String },
    FunctionNotFound { fn_name: String },
    OutOfLoop { kw: String },
    SpecialTypeNotFound { name: String },
}

#[derive(Debug, Clone, PartialEq)]
pub enum TypeIssue {
    WrongLiteralCombine {
        op_string: String,
        correct_literal_type: String,
        error_literal_type: String,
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

#[derive(Debug, Clone, PartialEq)]
pub enum StructIssue {
    FieldNotFound {
        struct_name: String,
        field_name: String,
    },
    FieldDuplicateSpecified {
        field_name: String,
    },
    MissingField {
        struct_name: String,
        field_name: String,
    },
}
