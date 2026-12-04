use crate::parser::tree::data::node::Key;
use crate::semantic::center::sema::Semantic;
use crate::semantic::symbol::data::kind_src::source_kind::SourceKind;

impl Semantic{
    pub fn stc_collect(&mut self, name_key : Key, kind : SourceKind ){
        self.stc.types.push(name_key);
        self.stc.kind.push(kind);

    }


}