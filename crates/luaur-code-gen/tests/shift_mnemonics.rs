//! The assembler log reads instruction names as C strings. Eight of them had no
//! terminating NUL, so whatever the linker placed behind them was printed too.

use luaur_code_gen::records::assembly_builder_a_64::AssemblyBuilderA64;
use luaur_code_gen::records::assembly_builder_x_64::AssemblyBuilderX64;
use luaur_code_gen::records::register_a_64::RegisterA64 as A;
use luaur_code_gen::records::register_x_64::RegisterX64 as X;

fn mnemonics(text: &str) -> Vec<&str> {
    text.lines()
        .filter_map(|line| line.split_whitespace().next())
        .collect()
}

#[test]
fn a64_immediate_shifts_and_bitfield_moves() {
    let mut build = AssemblyBuilderA64::assembly_builder_a_64_bool_i32(true, 0);
    build.lsl_register_a_64_register_a_64_u8(A::x1, A::x2, 3);
    build.lsr_register_a_64_register_a_64_u8(A::x1, A::x2, 3);
    build.asr_register_a_64_register_a_64_u8(A::x1, A::x2, 3);
    build.ror_register_a_64_register_a_64_u8(A::x1, A::x2, 3);
    build.ubfiz(A::x1, A::x2, 37, 5);
    build.ubfx(A::x1, A::x2, 37, 5);
    build.sbfiz(A::x1, A::x2, 37, 5);
    build.sbfx_register_a_64_register_a_64_u8_u8(A::x1, A::x2, 37, 5);
    build.finalize();

    assert_eq!(
        mnemonics(&build.text),
        ["lsl", "lsr", "asr", "ror", "ubfiz", "ubfx", "sbfiz", "sbfx"]
    );
}

#[test]
fn x64_shifts() {
    let mut build = AssemblyBuilderX64::assembly_builder_x_64_bool_i32(true, 0);
    build.sal(X::rax.into(), 1i32.into());
    build.sar(X::rax.into(), 1i32.into());
    build.shl(X::rax.into(), 1i32.into());
    build.shr(X::rax.into(), 1i32.into());
    build.rol(X::rax.into(), 1i32.into());
    build.ror(X::rax.into(), 1i32.into());
    build.finalize();

    assert_eq!(
        mnemonics(&build.text),
        ["sal", "sar", "shl", "shr", "rol", "ror"]
    );
}
