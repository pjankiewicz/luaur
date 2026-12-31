//! End-to-end string→number coverage through the runtime: `tonumber` and the
//! implicit coercion in arithmetic, which share `luaO_str2d`.
//!
//! By default a native build reads the text with the platform's C `strtod`; the
//! `pure-strtod` feature replaces it with luaur's own scanner on every target.
//! The unconditional tests hold either way. The `pure_strtod` module pins what
//! the feature changes. Forms that only differ by C library (`inf`, `nan`, hex
//! floats) are deliberately not asserted without the feature.

use luaur_rt::{Function, Lua};

/// Read each text through `tonumber` and through coercion, and compare the
/// bits. `None` is text that is not a number. The number crosses into Rust as
/// its bytes, because an integral `f64` otherwise arrives as an integer and
/// loses the sign of zero.
fn check(cases: &[(&str, Option<f64>)]) {
    let lua = Lua::new();
    let read: Function = lua
        .load(
            r#"
            local function hex(n)
                if n == nil then return "nil" end
                return (string.gsub(string.pack(">d", n), ".", function(c)
                    return string.format("%02x", string.byte(c))
                end))
            end
            return function(text)
                local ok, coerced = pcall(function() return -(-text) end)
                return hex(tonumber(text)), hex(if ok then coerced else nil)
            end
            "#,
        )
        .eval()
        .unwrap();
    for (text, expected) in cases {
        let expected = match expected {
            Some(n) => format!("{:016x}", n.to_bits()),
            None => "nil".to_string(),
        };
        let (number, coerced): (String, String) = read.call(*text).unwrap();
        assert_eq!(number, expected, "tonumber({text:?})");
        assert_eq!(coerced, expected, "coercion of {text:?}");
    }
}

#[test]
fn decimal_forms() {
    check(&[
        ("0", Some(0.0)),
        ("42", Some(42.0)),
        ("1.5", Some(1.5)),
        (".5", Some(0.5)),
        ("12.", Some(12.0)),
        ("5.e3", Some(5000.0)),
        ("007", Some(7.0)),
    ]);
}

#[test]
fn signs_and_spaces() {
    check(&[
        ("+7", Some(7.0)),
        ("-3.25", Some(-3.25)),
        ("-0", Some(-0.0)),
        ("  42", Some(42.0)),
        ("42  ", Some(42.0)),
        ("\t\n\x0b\x0c\r42\t\n\x0b\x0c\r", Some(42.0)),
        ("- 1", None),
        ("--1", None),
        ("+-1", None),
        ("1 2", None),
    ]);
}

#[test]
fn rounding() {
    check(&[
        // 0.1 written out in full, and just past a tie at 2^53.
        (
            "0.1000000000000000055511151231257827021181583404541015625",
            Some(0.1),
        ),
        ("9007199254740993", Some(9007199254740992.0)),
        ("9007199254740993.0000000001", Some(9007199254740994.0)),
        (
            "123456789012345678901234567890",
            Some(1.2345678901234568e29),
        ),
    ]);
}

#[test]
fn exponents_at_the_edges_of_the_range() {
    check(&[
        ("1e10", Some(1e10)),
        ("2.5E-3", Some(2.5e-3)),
        ("1e+2", Some(100.0)),
        ("1.7976931348623157e308", Some(f64::MAX)),
        ("1.7976931348623159e308", Some(f64::INFINITY)),
        ("1e309", Some(f64::INFINITY)),
        ("-1e309", Some(f64::NEG_INFINITY)),
        ("2.2250738585072014e-308", Some(f64::MIN_POSITIVE)),
        ("2.2250738585072011e-308", Some(2.225073858507201e-308)),
        ("4.9e-324", Some(f64::from_bits(1))),
        ("2e-324", Some(0.0)),
        ("-1e-400", Some(-0.0)),
        ("1e", None),
        ("1e+", None),
    ]);
}

#[test]
fn hex_integers() {
    check(&[
        ("0x10", Some(16.0)),
        ("0XfF", Some(255.0)),
        ("+0x10", Some(16.0)),
        ("-0x10", Some(-16.0)),
        ("-0x0", Some(-0.0)),
        (" 0x10 ", Some(16.0)),
        ("0x00000000000000000000ff", Some(255.0)),
        // Past 32 bits, where `c_ulong` ends on Windows and wasm32.
        ("0xffffffff", Some(4294967295.0)),
        ("0x100000000", Some(4294967296.0)),
        ("-0x100000000", Some(-4294967296.0)),
        // Ties round to even.
        ("0x20000000000001", Some(9007199254740992.0)),
        ("0x20000000000003", Some(9007199254740996.0)),
        ("0xffffffffffffffff", Some(18446744073709551616.0)),
    ]);
}

#[test]
fn not_numbers() {
    check(&[
        ("", None),
        ("   ", None),
        (".", None),
        ("+", None),
        ("abc", None),
        ("1_000", None),
        ("1,5", None),
        ("0x", None),
        ("0xg", None),
        ("0x 10", None),
        ("0x-10", None),
        ("0x10 1", None),
        ("0x0x10", None),
        ("00x10", None),
        ("12x4", None),
        ("1.0x4", None),
        ("x10", None),
    ]);
}

#[cfg(feature = "pure-strtod")]
mod pure_strtod {
    use super::check;

    #[test]
    fn hex_past_64_bits_saturates() {
        check(&[
            ("0x10000000000000000", Some(18446744073709551616.0)),
            ("0xfffffffffffffffffffff", Some(18446744073709551616.0)),
            ("-0xfffffffffffffffffffff", Some(-18446744073709551616.0)),
        ]);
    }

    #[test]
    fn hex_floats_inf_and_nan_are_not_numbers() {
        check(&[
            ("0x1p4", None),
            ("0x1.8", None),
            ("0x.8", None),
            ("inf", None),
            ("-inf", None),
            ("infinity", None),
            ("INF", None),
            ("nan", None),
            ("-nan", None),
            ("nan(1)", None),
        ]);
    }
}
