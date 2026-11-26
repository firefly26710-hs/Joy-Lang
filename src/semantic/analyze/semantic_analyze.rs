use std::sync::atomic::ATOMIC_USIZE_INIT;

use crate::parser::tree::ast::NONE;
use crate::semantic::center::sema::Semantic;
use crate::semantic::symbol::data::stmt_kind::StmtKind;

impl Semantic {
    pub fn analyze(&mut self) {
        self.collect_control_flow();
        self.print_control_flow();
        self.analyze_flow_context();
        self.check_ret_pos();
        if self.error.has_error {
            self.output_semantic_error();
        }
    }

    pub fn check_ret_pos(&self) {}
}
