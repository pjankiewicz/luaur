use crate::functions::allocate_string_type_attach::allocate_string_luau_allocator_string_view;
use crate::records::type_function_instance_type_pack::TypeFunctionInstanceTypePack;
use crate::records::type_pack_rehydration_visitor::TypePackRehydrationVisitor;
use luaur_ast::records::allocator::Allocator;
use luaur_ast::records::ast_name::AstName;
use luaur_ast::records::ast_type_pack::AstTypePack;
use luaur_ast::records::ast_type_pack_generic::AstTypePackGeneric;
use luaur_ast::records::location::Location;

impl TypePackRehydrationVisitor {
    #[inline]
    pub fn operator_call_6(&self, tfitp: &TypeFunctionInstanceTypePack) -> *mut AstTypePack {
        let allocator = unsafe { &mut *self.allocator };
        let func = unsafe { &*tfitp.function };
        let name = AstName {
            value: allocate_string_luau_allocator_string_view(allocator, &func.name),
        };
        let generic = AstTypePackGeneric::new(Location::default(), name);
        allocator.alloc(generic) as *mut AstTypePack
    }
}
