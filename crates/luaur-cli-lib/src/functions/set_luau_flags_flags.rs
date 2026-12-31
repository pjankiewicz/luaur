use luaur_common::records::f_value::FValue;

/// Sets every `Luau*` flag. Like `luaur_common::set_all_flags`, this never turns
/// the unfinished `export` value syntax on: it can produce invalid bytecode. It
/// can still be enabled by name.
pub fn set_luau_flags_bool(state: bool) {
    for flag in FValue::<bool>::registered() {
        let name = flag.name().to_bytes();
        let unfinished = name.starts_with(b"LuauExportValue");

        if name.starts_with(b"Luau") {
            flag.set(state && !unfinished);
        }
    }
}
