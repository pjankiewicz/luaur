use crate::records::allocator::Allocator;
use crate::records::entry::Entry;
use crate::records::entry_hash::EntryHash;
use luaur_common::records::dense_hash_set::DenseHashSet;

// `Entry` and `EntryHash` are their own record items (`records::entry`,
// `records::entry_hash`); the table just stores them.
/// Interns identifier names for the lexer/parser.
///
/// C++ `AstNameTable(Allocator&)` borrows an external allocator. The port owns
/// its arena instead (boxed, so the address is stable when the table moves):
/// a borrowed raw pointer could dangle once the caller's allocator was dropped
/// or moved (issue #42). Interned names live as long as the table.
#[derive(Debug)]
pub struct AstNameTable {
    pub(crate) data: DenseHashSet<Entry, EntryHash>,
    pub(crate) allocator: alloc::boxed::Box<Allocator>,
}
