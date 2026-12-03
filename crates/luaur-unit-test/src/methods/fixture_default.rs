//! `Default` for the test `Fixture` — port of `Fixture::Fixture(bool=false)`
//! (tests/Fixture.cpp:263) plus the in-class member initializers from
//! tests/Fixture.h:170-184.
//!
//! The two `ScopedFastFlag` members both default to `true` in the C++ in-class
//! initializers (`sff_DebugLuauFreezeArena{FFlag::DebugLuauFreezeArena, true}`,
//! `sff_DebugLuauAlwaysShowConstraintSolvingIncomplete{..., true}`).
use crate::records::fixture::Fixture;
use crate::records::test_config_resolver::TestConfigResolver;
use crate::records::test_file_resolver::TestFileResolver;
use crate::type_aliases::scoped_fast_flag::ScopedFastFlag;
use alloc::vec::Vec;
use luaur_analysis::records::internal_error_reporter::InternalErrorReporter;
use luaur_analysis::records::null_module_resolver::NullModuleResolver;
use luaur_analysis::records::type_arena::TypeArena;
use luaur_ast::records::allocator::Allocator;
use luaur_ast::records::ast_name_table::AstNameTable;

impl Default for Fixture {
    fn default() -> Self {
        let allocator = Allocator::allocator();
        let name_table = AstNameTable::new();

        Fixture {
            sff_debug_luau_freeze_arena: ScopedFastFlag::new(
                &luaur_common::FFlag::DebugLuauFreezeArena,
                true,
            ),
            sff_debug_luau_always_show_constraint_solving_incomplete: ScopedFastFlag::new(
                &luaur_common::FFlag::DebugLuauAlwaysShowConstraintSolvingIncomplete,
                true,
            ),
            file_resolver: TestFileResolver::default(),
            config_resolver: TestConfigResolver::default(),
            module_resolver: NullModuleResolver::default(),
            source_module: None,
            ice: InternalErrorReporter::default(),
            allocator,
            name_table,
            arena: TypeArena::default(),
            has_dumped_errors: false,
            for_autocomplete: false,
            frontend: None,
            builtin_types: core::ptr::null_mut(),
            dynamic_scoped_ints: Vec::new(),
        }
    }
}
