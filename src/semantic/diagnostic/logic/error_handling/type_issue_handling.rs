use crate::parser::tree::data::ast::NodeIdx;
use crate::parser::tree::data::node::Key;
use crate::semantic::center::sema::Semantic;
use crate::semantic::diagnostic::data::type_issue::TypeIssue;
use crate::semantic::diagnostic::data::type_msg_data::TypeMsgData;
use crate::semantic::symbol::data::btype::BType;
use crate::semantic::symbol::data::ty::Type;

impl Semantic{
    pub fn error_between_op_literal_literal(
        &mut self,
        op_key      : Key,
        l_node_type : BType,
        r_node_type : BType
    ){

        let span_id = self.error.span_ids[op_key as usize] as usize;
        let(start, end) = self.intervals[op_key as usize].get();
        let line = span_id + 1;

        let op_string = self.from_op_to_string(op_key);
        let left_literal_type = from_type_state_to_string(&l_node_type);
        let right_literal_type = from_type_state_to_string(&r_node_type);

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

    pub fn error_between_op_literal(
        &mut self,
        op_key              : Key,
        corr_literal_type   : BType,
        error_literal_type  : BType,
    ){

        self.error.has_error = true;

        let span_id = self.error.span_ids[op_key as usize] as usize;
        let line = span_id + 1;

        let interval = &self.intervals[op_key as usize];
        let start = interval.start as usize;
        let end = interval.end as usize;


        let op_string = self.input[start..end].to_string();
        let correct_literal_type = from_type_state_to_string(&corr_literal_type);
        let error_literal_type = from_type_state_to_string(&error_literal_type);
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
        op_key : Key,
        expected_type : &BType,
    ){
        self.error.has_error = true;

        let (start, end) = self.intervals[op_key as usize].get();
        let span_id = self.error.span_ids[op_key as usize] as usize;
        let line = span_id + 1;


        let expected_type_string = from_type_to_string(*expected_type).to_string();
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
        correct_literal_type : &BType,
        error_literal_type   : &BType
    ){
        self.error.has_error = true;


        let span_id = self.error.span_ids[op_key as usize] as usize;
        let line = span_id + 1;

        let (start, end) = self.intervals[op_key as usize].get();


        let expected_type = from_type_state_to_string(correct_literal_type);
        let actual_type = from_type_state_to_string(error_literal_type);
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

    pub fn error_mismatch_type_with_expression(
        &mut self,
        expr_idx      : NodeIdx,
        declared_type : &BType,
        expr_type     : &BType,
    ){
        self.error.has_error = true;

        let (start_tok_key, end_tok_key)  = self.get_min_and_max_key(expr_idx as usize);

        let span_id = self.error.span_ids[start_tok_key] as usize;
        let line = span_id + 1;

        let start_interval = &self.intervals[start_tok_key];
        let start = start_interval.start as usize;

        let end_interval = &self.intervals[end_tok_key];
        let end = end_interval.end  as usize;


        let expected_type = from_type_to_string(*declared_type).to_string();
        let actual_type =  from_type_to_string(*expr_type).to_string();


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

    pub fn error_expression_out_of_range(&mut self, expr_idx : NodeIdx, expected_type : &BType){
        self.error.has_error = true;

        let (start_tok_key, end_tok_key)  = self.get_min_and_max_key(expr_idx as usize);

        let span_id = self.error.span_ids[start_tok_key] as usize;
        let line = span_id + 1;

        let start_interval = &self.intervals[start_tok_key];
        let start = start_interval.start as usize;

        let end_interval = &self.intervals[end_tok_key];
        let end = end_interval.end as usize;


        let expected_type_string = from_type_to_string(*expected_type).to_string();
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
        error_expr_type : BType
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
        let right_type = from_type_state_to_string(&error_expr_type);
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


}



pub fn from_type_to_string(ty : BType) -> String{
    match ty{
        BType::i8   => "i8",
        BType::i16  => "i16",
        BType::i32  => "i32",
        BType::i64  => "i64",
        BType::i128 => "i128",
        BType::f32  => "f32",
        BType::f64  => "f64",
        BType::bool => "bool",
        BType::phi  => "phi",
        _ => unreachable!()
    }.to_string()
}

fn from_type_state_to_string(ty : &BType) -> String{
    match ty{
        BType::i8 | BType::i16 | BType::i32 | BType::i64 | BType::i128 => {
            "{integer}"
        },
        BType::f32 | BType::f64 => {
            "{float}"
        },
        BType::bool => {
           "bool"
        }
        _ => unreachable!()
    }.to_string()
}
