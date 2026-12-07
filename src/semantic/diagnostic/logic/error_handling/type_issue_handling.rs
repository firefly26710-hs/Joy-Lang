use crate::parser::tree::data::ast::NodeIdx;
use crate::parser::tree::data::node::Key;
use crate::semantic::center::sema::Semantic;
use crate::semantic::diagnostic::data::type_issue::TypeIssue;
use crate::semantic::diagnostic::data::type_msg_data::TypeMsgData;
use crate::semantic::symbol::data::typ::Type;
use crate::semantic::symbol::StType::StType;
use crate::semantic::type_check::data::type_state::TypeState;

impl Semantic{
    pub fn error_between_illegal_op_using(
        &mut self,
        op_key      : Key,
        l_node_type : Type,
        r_node_type : Type
    ){

        let span_id = self.error.span_ids[op_key as usize] as usize;
        let(start, end) = self.intervals[op_key as usize].get();
        let line = span_id + 1;

        let op_string = self.from_op_to_string(op_key);
        let left_literal_type = from_btype_to_string(l_node_type);
        let right_literal_type = from_btype_to_string(r_node_type);

        let issue = TypeIssue::MismatchBetweenLiteralOpLiteral {op_string, left_literal_type, right_literal_type};
        self.error.type_msg_data.push(
            TypeMsgData::new(
                issue.clone(),
                line,
                start,
                end,
                span_id
            )
        );


    }

    pub fn error_mismatch_between_two_type_state(
        &mut self,
        op_key              : Key,
        corr_type_state     : &TypeState,
        error_type_state    : &TypeState,
    ){
        self.error.has_error = true;

        let span_id = self.error.span_ids[op_key as usize] as usize;
        let line = span_id + 1;

        let interval = &self.intervals[op_key as usize];
        let start = interval.start as usize;
        let end = interval.end as usize;


        let op_string = self.input[start..end].to_string();
        let correct_literal_type = from_type_state_to_string(&corr_type_state);
        let error_literal_type = from_type_state_to_string(&error_type_state);
        let issue = TypeIssue::MismatchBetweenOpLiteral {op_string, correct_literal_type, error_literal_type};
        self.error.type_msg_data.push(
            TypeMsgData::new(
                issue.clone(),
                line,
                start,
                end,
                span_id
            )
        );

    }
    pub fn error_literal_out_of_range(
        &mut self,
        wrong_literal_key : Key,
        expected_type : &StType,
    ){
        self.error.has_error = true;

        let (start, end) = self.intervals[wrong_literal_key as usize].get();
        let span_id = self.error.span_ids[wrong_literal_key as usize] as usize;
        let line = span_id + 1;


        let expected_type_string = self.from_type_to_string(*expected_type).to_string();
        let issue = TypeIssue::LiteralOutOfRange {expected_type_string};

        self.error.type_msg_data.push(
            TypeMsgData::new(
                issue.clone(),
                line,
                start,
                end,
                span_id
            )
        );

    }

    pub fn error_mismatch_type_between_literal_literal(
        &mut self,
        op_key               : Key,
        correct_literal_type : &Type,
        error_literal_type   : &Type
    ){
        self.error.has_error = true;


        let span_id = self.error.span_ids[op_key as usize] as usize;
        let line = span_id + 1;

        let (start, end) = self.intervals[op_key as usize].get();


        let expected_type = from_btype_to_string(*correct_literal_type);
        let actual_type = from_btype_to_string(*error_literal_type);
        let issue = TypeIssue::MismatchType {expected_type, actual_type};

        self.error.type_msg_data.push(
            TypeMsgData::new(
                issue.clone(),
                line,
                start,
                end,
                span_id
            )
        );


    }

    pub fn error_variable_mismatch_type(
        &mut self,
        wrong_key     : Key,
        correct_type  : &StType,
        error_type    : &StType,
    ){
        self.error.has_error = true;



        let span_id = self.error.span_ids[wrong_key as usize] as usize;
        let line = span_id + 1;

        let (start, end) = self.intervals[wrong_key as usize].get();


        let expected_type = self.from_type_to_string(*correct_type).to_string();
        let actual_type =  self.from_type_to_string(*error_type).to_string();


        let issue = TypeIssue::MismatchType {expected_type, actual_type};
        self.error.type_msg_data.push(
            TypeMsgData::new(
                issue.clone(),
                line,
                start,
                end,
                span_id
            )
        );

    }

    pub fn error_variable_out_of_range(
        &mut self,
        wrong_var_key : Key,
        expected_type : &Type
    ){
        self.error.has_error = true;

        let span_id = self.error.span_ids[wrong_var_key as usize] as usize;
        let line = span_id + 1;

        let (start, end) = self.intervals[wrong_var_key as usize].get();

        let expected_type_string = from_btype_to_string(*expected_type);
        let issue = TypeIssue::LiteralOutOfRange {expected_type_string};

        self.error.type_msg_data.push(
            TypeMsgData::new(
                issue.clone(),
                line,
                start,
                end,
                span_id
            )
        );
    }

    pub fn error_mismatch_expression_type(
        &mut self,
        expr_idx      : NodeIdx,
        declared_type : &StType,
        expr_type     : &StType,
    ){
        self.error.has_error = true;
        let(start_key, end_key) = self.get_min_and_max_key(expr_idx as usize);
        let span_id = self.error.span_ids[start_key] as usize;
        let line = span_id + 1;

        let start_interval = &self.intervals[start_key];
        let start = start_interval.start as usize;

        let end_interval = &self.intervals[end_key];
        let end = end_interval.end as usize;


        let expected_type = self.from_type_to_string(*declared_type).to_string();
        let actual_type =  self.from_type_to_string(*expr_type).to_string();


        let issue = TypeIssue::MismatchType {expected_type, actual_type};
        self.error.type_msg_data.push(
            TypeMsgData::new(
                issue.clone(),
                line,
                start,
                end,
                span_id
            )
        );
    }

    pub fn error_expression_out_of_range(&mut self, expr_idx : NodeIdx, expected_type : &Type){
        self.error.has_error = true;

        let (start_tok_key, end_tok_key)  = self.get_min_and_max_key(expr_idx as usize);

        let span_id = self.error.span_ids[start_tok_key] as usize;
        let line = span_id + 1;

        let start_interval = &self.intervals[start_tok_key];
        let start = start_interval.start as usize;

        let end_interval = &self.intervals[end_tok_key];
        let end = end_interval.end as usize;


        let expected_type_string = from_btype_to_string(*expected_type).to_string();
        let issue = TypeIssue::ExpressionLiteralOutOfRange {expected_type_string};

        self.error.type_msg_data.push(
            TypeMsgData::new(
                issue.clone(),
                line,
                start,
                end,
                span_id
            )
        );
    }

    pub fn error_unary_mismatch_type(
        &mut self,
        op_key : Key,
        error_expr_idx : NodeIdx,
        error_expr_type : Type
    ){
        self.error.has_error = true;

        let (start_tok_key, end_tok_key)  = self.get_min_and_max_key(error_expr_idx as usize);

        let span_id = self.error.span_ids[start_tok_key] as usize;
        let line = span_id + 1;

        let start_interval = &self.intervals[start_tok_key];
        let start = start_interval.start as usize;

        let end_interval = &self.intervals[end_tok_key];
        let end = end_interval.end as usize;

        let interval = &self.intervals[op_key as usize];
        let op_start = interval.start as usize;
        let op_end = interval.end as usize;
        
        let unary_op = self.input[op_start..op_end].to_string();
        let right_type = from_btype_to_string(error_expr_type);
        let issue = TypeIssue::UnaryMismatchType {unary_op, right_type};

        self.error.type_msg_data.push(
            TypeMsgData::new(
                issue.clone(),
                line,
                start,
                end,
                span_id
            )
        );


    }

    pub fn from_type_to_string(&self, ty : StType) -> String{
        match ty {
            StType::BType(ty)  => from_btype_to_string(ty),
            StType::SType(key)  => {
                let(start, end) = self.intervals[key as usize].get();
                self.input[start..end].to_string()
            }
        }
    }


}



pub fn from_btype_to_string(ty : Type) -> String{
    match ty{
        Type::i8   => "i8",
        Type::i16  => "i16",
        Type::i32  => "i32",
        Type::i64  => "i64",
        Type::i128 => "i128",
        Type::f32  => "f32",
        Type::f64  => "f64",
        Type::bool => "bool",
        Type::phi  => "phi",
        _ => unreachable!()
    }.to_string()
}

fn from_type_state_to_string(ty : &TypeState) -> String{
    match ty{
        TypeState::UndefInt(_, _) => "integer",
        TypeState::UndefFlt(_) => "float",
        TypeState::Bool(_)  => "bool",
        _ => unreachable!()
    }.to_string()
}
