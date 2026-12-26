use crate::diagnostic::collect_logic::parser_collect::IGNORE;
use crate::lexer::tokenizer::source::interval::Interval;
use crate::semantic::symbol::st_type::StType;
use crate::semantic::center::sema::Semantic;

// Function Issue
impl Semantic{
    pub fn error_duplicate_function_name(&mut self, name_key: usize)
    {
        self.error.has_error = true;

        let mut strings = Vec::new();
        let interval = &self.intervals[name_key];
        let(start, end) = interval.get();
        let fn_string = self.input[start..end].to_string();
        strings.push(IGNORE.to_string());
        strings.push(fn_string);

        assert_eq!(strings.len(), 2);
        self.error.push_token_msg_data(
            name_key, interval.clone(), strings, 1, 0
        );
    }

    pub fn error_ret_void_but_find_expr(&mut self, expr_idx: usize, expr_type: &StType)
    {
        self.error.has_error = true;
        let mut strings = Vec::new();
        let(start_key, end_key) = self.get_min_and_max_key(expr_idx);
        let start = self.intervals[start_key].start;
        let end = self.intervals[end_key].end;

        let expr_type = self.from_type_to_string(*expr_type);
        strings.push(IGNORE.to_string());
        strings.push(expr_type);

        assert_eq!(strings.len(), 2);
        self.error.push_token_msg_data(
            start_key, Interval::new(start, end), strings, 1, 1
        );
    }

    pub fn error_ret_not_void_but_no_expr(&mut self, ret_type_key: usize, ret_type: &StType)
    {
        self.error.has_error = true;

        let mut strings = Vec::new();
        let interval = &self.intervals[ret_type_key];
        strings.push(IGNORE.to_string());
        strings.push(self.from_type_to_string(*ret_type));

        assert_eq!(strings.len(), 2);
        self.error.push_token_msg_data(
            ret_type_key, interval.clone(), strings, 1, 2
        );
    }

    pub fn error_argc_number(
        &mut self,
        fn_name_key: usize,
        corr_argc_num : usize,
        actual_argc_num : usize
    )
    {
        self.error.has_error = true;

        let mut strings = Vec::new();
        let interval = &self.intervals[fn_name_key];
        let corr_argc_num = corr_argc_num.to_string();
        let actual_argc_num = actual_argc_num.to_string();
        strings.push(corr_argc_num);
        strings.push(actual_argc_num);

        assert_eq!(strings.len(), 2);
        self.error.push_token_msg_data(
            fn_name_key, interval.clone(), strings, 1, 3
        )

    }



}

// ScopeIssue
impl Semantic{
    pub fn error_variable_not_in_this_scope(&mut self, name_key: usize)
    {
        self.error.has_error = true;

        let mut strings = Vec::new();
        let interval = &self.intervals[name_key];
        let(start, end) = interval.get();
        let var_string = self.input[start..end].to_string();
        strings.push(IGNORE.to_string());
        strings.push(var_string);

        assert_eq!(strings.len(), 2);
        self.error.push_token_msg_data(
            name_key, interval.clone(), strings, 2, 0
        )
    }

    pub fn error_function_not_found(&mut self, name_key: usize)
    {
        self.error.has_error = true;

        let mut strings = Vec::new();
        let interval = &self.intervals[name_key];
        let(start, end) = interval.get();
        let fn_string = self.input[start..end].to_string();
        strings.push(IGNORE.to_string());
        strings.push(fn_string);

        assert_eq!(strings.len(), 2);
        self.error.push_token_msg_data(
            name_key, interval.clone(), strings, 2, 1
        )
    }

    pub fn error_out_of_loop(&mut self, kw_node_idx: usize)
    {
        self.error.has_error = true;

        let mut strings = Vec::new();
        let key = self.nodes[kw_node_idx].key as usize;
        let interval = &self.intervals[key];
        let(start, end) = interval.get();
        let fn_string = self.input[start..end].to_string();
        strings.push(IGNORE.to_string());
        strings.push(fn_string);

        assert_eq!(strings.len(), 2);
        self.error.push_token_msg_data(
            key, interval.clone(), strings, 2, 2
        )
    }

    pub fn error_special_type_not_found(&mut self, name_key : usize)
    {
        self.error.has_error = true;


        let mut strings = Vec::new();
        let interval = &self.intervals[name_key];
        let(start, end) = interval.get();
        let name = self.input[start..end].to_string();

        strings.push(IGNORE.to_string());
        strings.push(name);

        assert_eq!(strings.len(), 2);
        self.error.push_token_msg_data(
            name_key, interval.clone(), strings, 2, 3
        )
    }
}


//TypeIssue
impl Semantic {
    pub fn error_literal_combine(
        &mut self,
        op_key: usize,
        corr_type  : StType,
        error_type : StType,
    )
    {
        self.error.has_error = true;

        let mut strings = Vec::new();
        let interval = self.intervals[op_key].clone();
        let op_string = self.as_string(op_key);
        let l_type = self.from_type_to_string(corr_type);
        let r_type = self.from_type_to_string(error_type);

        strings.push(l_type);
        strings.push(r_type);
        strings.push(op_string);

        assert_eq!(strings.len(), 3);
        self.error.push_token_msg_data(
            op_key, interval, strings, 3, 0
        );

    }

    pub fn error_deftype_combine(
        &mut self,

    )
    {
        self.error.has_error = true;
        todo!()
    }

    pub fn error_literal_out_of_range(&mut self, wrong_expr: usize, expected_type: &StType)
    {
        self.error.has_error = true;

        let mut strings = Vec::new();
        let (token_start, token_end) = self.get_min_and_max_key(wrong_expr);
        let (start, end) = (self.intervals[token_start].start, self.intervals[token_end].end);
        let expected_type_string = self.from_type_to_string(*expected_type);
        strings.push(IGNORE.to_string());
        strings.push(expected_type_string);


        assert_eq!(strings.len(), 2);
        self.error.push_token_msg_data(
            token_start, Interval::new(start, end), strings, 3, 1
        );
    }

    pub fn error_deftype_out_of_range(&mut self, wrong_var_key: usize, expected_type: &StType)
    {
        self.error.has_error = true;

        let mut strings = Vec::new();
        let interval = self.intervals[wrong_var_key].clone();
        let expected_type_string = self.from_type_to_string(*expected_type);
        strings.push(IGNORE.to_string());
        strings.push(expected_type_string);

        assert_eq!(strings.len(), 2);
        self.error.push_token_msg_data(
            wrong_var_key, interval, strings, 3, 1
        )
    }

    pub fn error_expr_out_of_range(&mut self, expr : usize,expected_type : StType)
    {
        self.error.has_error = true;

        let (token_start, token_end) = self.get_min_and_max_key(expr);
        let (start, end) = (self.intervals[token_start].start, self.intervals[token_end].end);
        let mut strings = Vec::new();
        let expected_type_string = self.from_type_to_string(expected_type);
        strings.push(expected_type_string);

        assert_eq!(strings.len(), 2);
        self.error.push_token_msg_data(
            token_start, Interval::new(start, end), strings, 3, 1
        )
    }
    

    pub fn error_variable_mismatch_type(
            &mut self,
            wrong_key: usize,
            correct_type: &StType,
            error_type: &StType,
    )
    {
        self.error.has_error = true;

        let mut strings = Vec::new();
        let interval = self.intervals[wrong_key].clone();
        let expected_type = self.from_type_to_string(*correct_type);
        let actual_type = self.from_type_to_string(*error_type);
        strings.push(expected_type);
        strings.push(actual_type);

        assert_eq!(strings.len(), 2);
        self.error.push_token_msg_data(
            wrong_key, interval, strings, 3, 2
        )
    }



    pub fn error_mismatch_expression_type(
        &mut self,
        expr_idx: usize,
        expected_type : &StType,
        expr_type     : &StType,
    )
    {
        self.error.has_error = true;

        let mut strings = Vec::new();
        let (start_key, end_key) = self.get_min_and_max_key(expr_idx);
        let start = self.intervals[start_key].start;
        let end = self.intervals[end_key].end;

        let expected_type = self.from_type_to_string(*expected_type).to_string();
        let actual_type = self.from_type_to_string(*expr_type).to_string();
        strings.push(expected_type);
        strings.push(actual_type);

        assert_eq!(strings.len(), 2);
        self.error.push_token_msg_data(
            start_key, Interval::new(start, end), strings, 3, 2
        );
    }

    pub fn error_expression_out_of_range(&mut self, expr_idx: usize, expected_type: &StType)
    {
        self.error.has_error = true;

        let mut strings = Vec::new();
        let (start_key, end_key) = self.get_min_and_max_key(expr_idx);
        let start = self.intervals[start_key].start;
        let end = self.intervals[end_key].end;

        let expected_type = self.from_type_to_string(*expected_type);
        strings.push(IGNORE.to_string());
        strings.push(expected_type);
        assert_eq!(strings.len(), 2);

        self.error.push_token_msg_data(
            start_key, Interval::new(start, end), strings, 3, 3
        );
    }
    
    pub fn error_unary_mismatch_type(
            &mut self,
            op_key: usize,
            error_expr_idx: usize,
            error_expr_type: StType,
    ){
        self.error.has_error = true;
        
        let mut strings = Vec::new();
        let (start_key, end_key) = self.get_min_and_max_key(error_expr_idx);
        let start = self.intervals[start_key].start;
        let end = self.intervals[end_key].end;

        let (o_start, o_end) = self.intervals[op_key].get();
        let op_string = self.input[o_start..o_end].to_string();
        let right_type = self.from_type_to_string(error_expr_type);


        strings.push(IGNORE.to_string());
        strings.push(right_type);
        strings.push(op_string);

        assert_eq!(strings.len(), 3);
        self.error.push_token_msg_data(
            start_key, Interval::new(start, end), strings, 3, 4
        );
        
    }
}

//Struct Issue
impl Semantic {
    pub fn error_field_not_found(&mut self, struct_name_key : usize, field_name_key : usize)
    {
        self.error.has_error = true;

        let mut strings = Vec::new();
        let interval = &self.intervals[field_name_key];
        let struct_name = self.as_string(struct_name_key);
        let field_name = self.as_string(field_name_key);

        strings.push(IGNORE.to_string());
        strings.push(field_name);
        strings.push(struct_name);

        assert_eq!(strings.len(), 3);
        self.error.push_token_msg_data(
            field_name_key, interval.clone(), strings, 4, 0
        );
    }

    pub fn error_field_duplicate_specified(&mut self, field_name_key : usize)
    {
        self.error.has_error = true;

        let mut strings = Vec::new();
        let interval = &self.intervals[field_name_key];
        let field_name = self.as_string(field_name_key);

        strings.push(IGNORE.to_string());
        strings.push(field_name);
        assert_eq!(strings.len(), 2);
        self.error.push_token_msg_data(
            field_name_key, interval.clone(), strings, 4, 1
        );
    }

    pub fn error_missing_field(&mut self, struct_name_key : usize, field_name_key : usize)
    {
        self.error.has_error = true;

        let mut strings = Vec::new();
        let interval = &self.intervals[struct_name_key];
        let struct_name = self.as_string(struct_name_key);
        let field_name = self.as_string(field_name_key);

        strings.push(IGNORE.to_string());
        strings.push(struct_name);
        strings.push(field_name);

        assert_eq!(strings.len(), 3);
        self.error.push_token_msg_data(
            struct_name_key, interval.clone(), strings, 4, 2
        );
    }


}