//! Regression test for issue #42: `AstNameTable` used to keep a raw pointer to
//! a caller-provided `Allocator`, so dropping or moving that allocator left the
//! table interning new names through a dangling pointer. The table now owns its
//! arena, so the issue's reproducer is plain safe code and sound. Run it under
//! Miri to check the memory side, not just the result.

use luaur_ast::records::allocator::Allocator;
use luaur_ast::records::ast_name::AstName;
use luaur_ast::records::ast_name_table::AstNameTable;
use luaur_ast::records::parse_options::ParseOptions;
use luaur_ast::records::parser::Parser;

fn intern(names: &mut AstNameTable, name: &str) -> AstName {
    names.get_or_add(name.as_ptr().cast(), name.len())
}

#[test]
fn name_table_outlives_and_moves_independently_of_parse_allocators() {
    // The first parse allocator is dropped at the end of the block; the table
    // must not depend on it.
    let (names, first) = {
        let mut first_alloc = Allocator::allocator();
        let mut names = AstNameTable::new();
        let src = "local first_name = 1\nreturn first_name\n";
        let r = Parser::parse(
            src,
            src.len(),
            &mut names,
            &mut first_alloc,
            ParseOptions::default(),
        );
        assert!(r.errors.is_empty());
        let first = intern(&mut names, "first_name");
        (names, first)
    };

    // Move the table to a new address, then intern through it again.
    let mut moved = Box::new(names);
    let mut alloc = Allocator::allocator();
    let src = "local some_new_name = 1\nreturn some_new_name\n";
    let r = Parser::parse(
        src,
        src.len(),
        &mut moved,
        &mut alloc,
        ParseOptions::default(),
    );
    assert!(r.errors.is_empty());
    drop(alloc);

    // Interning is stable across the move and the dropped allocators: the same
    // name resolves to the same table-owned storage.
    assert_eq!(intern(&mut moved, "first_name").value, first.value);
    let added = intern(&mut moved, "some_new_name");
    assert!(!added.value.is_null());
    assert_eq!(intern(&mut moved, "some_new_name").value, added.value);
    assert_ne!(
        added.value,
        src.as_ptr().cast(),
        "names are copied into the table's arena"
    );
}
