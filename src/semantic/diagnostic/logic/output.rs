use crate::semantic::center::sema::Semantic;
use std::process::exit;
use crate::diagnostic::output_logic::define::PrintMsg;

impl Semantic {
    pub fn output_semantic_error(&self) {
        if self.error.has_error {
            for msg_data in &self.error.token_msg_data {
                msg_data.build_message(&self.error, &self.input)
            }
            exit(1);
        }
    }
}
