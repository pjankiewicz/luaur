use luaur_ast::records::allocator::Allocator;
use luaur_ast::records::ast_name_table::AstNameTable;

#[derive(Debug)]
#[repr(C)]
pub struct JsonEncoderFixture {
    pub allocator: Allocator,
    pub names: AstNameTable,
}

impl JsonEncoderFixture {
    pub fn new() -> Self {
        let allocator = Allocator::allocator();
        let names = AstNameTable::new();
        Self { allocator, names }
    }
}
