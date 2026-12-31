//! `--fflags=` parsing (`CLI/src/Flags.cpp`). The parser used to read each key
//! and value as a C string, which runs on to the end of the whole list, so the
//! documented `Name=true` form never matched a flag.

use luaur_cli_lib::functions::set_luau_flags_flags_alt_b::set_luau_flags_c_char;
use luaur_common::FFlag;

/// One test, because flags are process-wide.
#[test]
fn each_list_entry_sets_only_its_own_flag() {
    let flags = || {
        (
            FFlag::LuauInstantiateInSubtyping.get(),
            FFlag::LuauSolverV2.get(),
            FFlag::DebugLuauTimeTracing.get(),
        )
    };
    FFlag::LuauInstantiateInSubtyping.set(false);
    FFlag::LuauSolverV2.set(true);
    FFlag::DebugLuauTimeTracing.set(false);

    // First, middle and last entry; explicit values and the bare form.
    set_luau_flags_c_char(
        c"LuauInstantiateInSubtyping=true,LuauSolverV2=false,DebugLuauTimeTracing".as_ptr(),
    );
    assert_eq!(flags(), (true, false, true));

    set_luau_flags_c_char(c"DebugLuauTimeTracing=False,LuauSolverV2=True,".as_ptr());
    assert_eq!(flags(), (true, true, false));

    // Unknown names and values are reported and change nothing.
    set_luau_flags_c_char(c"LuauNoSuchFlag=true,LuauSolverV2=maybe".as_ptr());
    assert_eq!(flags(), (true, true, false));

    // A bare `false` applies to every `Luau*` flag, also inside a longer list.
    set_luau_flags_c_char(c"false,DebugLuauTimeTracing=true".as_ptr());
    assert_eq!(flags(), (false, false, true));
}
