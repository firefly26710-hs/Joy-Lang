use crate::diagnostic::output_logic::define::PrintMsg;
use crate::lexer::center::lex::Lexer;
use crate::semantic::center::sema::Semantic;
use std::process::exit;

impl Lexer {
    pub fn string_output_error(&self) {
        if self.error.has_error {
            for msg_data in &self.error.string_msg_data {
                msg_data.build_message(&self.error, &self.tokenizer.input);
            }
            exit(1);
        }
    }
}

impl Semantic {
    pub fn output_token_error(&self) {
        if self.error.has_error {
            for msg_data in &self.error.token_msg_data {
                msg_data.build_message(&self.error, &self.input);
            }
            exit(1);
        }
    }
}
