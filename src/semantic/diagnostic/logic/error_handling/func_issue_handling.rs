use crate::parser::tree::data::ast::NodeIdx;
use crate::parser::tree::data::node::Key;
use crate::semantic::diagnostic::data::func_issue::FunctionIssue;
use crate::semantic::diagnostic::data::func_msg_data::FuncMsgData;
use crate::semantic::center::sema::Semantic;
use crate::semantic::diagnostic::logic::error_handling::type_issue_handling::from_btype_to_string;
use crate::semantic::symbol::data::typ::Type;
use crate::semantic::symbol::StType::StType;

impl Semantic{
    pub fn error_duplicate_function_name(&mut self, name_key : Key){
        self.error.has_error = true;

        let span_id = self.error.span_ids[name_key as usize] as usize;
        let line = span_id + 1;

        let (start, end) = self.intervals[name_key as usize].get();


        let fn_string = self.input[start..end].to_string();
        let issue = FunctionIssue::DuplicateFunctionName {fn_string };

        self.error.func_msg_data.push(
            FuncMsgData::new(
                issue.clone(),
                line,
                start,
                end,
                span_id
            )
        );
    }
    
    pub fn error_mismatch_ret_type(&mut self, expr_idx : NodeIdx, expected_type : &Type, actual_type : &Type){
        self.error.has_error = true;

        let (start_tok_key, end_tok_key)  = self.get_min_and_max_key(expr_idx as usize);

        let span_id = self.error.span_ids[start_tok_key] as usize;
        let line = span_id + 1;

        let start_interval = &self.intervals[start_tok_key];
        let start = start_interval.start as usize;
        
        let end_interval = &self.intervals[end_tok_key];
        let end = end_interval.end as usize;

        let ret_type = from_btype_to_string(*expected_type);
        let expr_type = from_btype_to_string(*actual_type);
        let issue = FunctionIssue::MismatchRetType {ret_type, expr_type};

        self.error.func_msg_data.push(
            FuncMsgData::new(
                issue.clone(),
                line,
                start,
                end,
                span_id
            )
        );
    }
    
    pub fn error_void_but_expr(&mut self, expr_idx : NodeIdx, expr_type : &StType){
        self.error.has_error = true;

        let (start_tok_key, end_tok_key)  = self.get_min_and_max_key(expr_idx as usize);

        let span_id = self.error.span_ids[start_tok_key] as usize;
        let line = span_id + 1;

        let start_interval = &self.intervals[start_tok_key];
        let start = start_interval.start as usize;

        let end_interval = &self.intervals[end_tok_key];
        let end = end_interval.end as usize;

       
        let expr_type = self.from_type_to_string(*expr_type);
        let issue = FunctionIssue::VoidButExpr{expr_type};

        self.error.func_msg_data.push(
            FuncMsgData::new(
                issue.clone(),
                line,
                start,
                end,
                span_id
            )
        );
    }
    
    pub fn error_no_void_no_expr(&mut self, ret_key : Key, ret_type : &StType){
        self.error.has_error = true;
        
        let (start, end) = self.intervals[ret_key as usize].get();
        let span_id = self.error.span_ids[ret_key as usize] as usize;
        let line = span_id + 1;

        let ret_type = self.from_type_to_string(*ret_type);
        let issue = FunctionIssue::NoVoidButNoExpr{ret_type};

        self.error.func_msg_data.push(
            FuncMsgData::new(
                issue.clone(),
                line,
                start,
                end,
                span_id
            )
        );
    }
    
    pub fn error_no_void_no_ret(&mut self, ret_type_key : Key, ret_type : &StType){
        self.error.has_error = true;

        let (start, end) = self.intervals[ret_type_key as usize].get();
        let span_id = self.error.span_ids[ret_type_key as usize] as usize;
        let line = span_id + 1;

        let ret_type = self.from_type_to_string(*ret_type);
        let issue = FunctionIssue::NoVoidNoRet{ret_type};

        self.error.func_msg_data.push(
            FuncMsgData::new(
                issue.clone(),
                line,
                start,
                end,
                span_id
            )
        );
    }
    
    
}