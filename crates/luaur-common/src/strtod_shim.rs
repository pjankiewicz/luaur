//! Pure-Rust `strtod` for wasm, and for every target under `pure-strtod`.
//!
//! `wasm32-unknown-unknown` (the web playground) ships no libc, so the VM's
//! `extern "C" { fn strtod }` (used by `luaO_str2d` for runtime string→number,
//! e.g. `tonumber("1.5")`) has no provider there. The build used to stub it to
//! `{ 0.0 }` *and never write `endptr`*, so `luaO_str2d` dereferenced a null
//! `endptr` — every wasm build crashed (debug) / returned `0.0` (release) on any
//! runtime string→number conversion. (Number *literals* are handled by the lexer,
//! so this only bit `tonumber`/coercion at runtime; native used real libc and was
//! never affected. Found by fuzzing the wasm32 target.)
//!
//! The scanning core ([`parse_c_double`]) is target-independent and unit-tested
//! natively; only the `#[no_mangle]` C entry point is wasm-gated. It provides the
//! symbol on `unknown` and, since (like the existing `strtoul` shim) it does not
//! clash with wasi-libc, on `wasm32-wasip1` too.
//!
//! With the `pure-strtod` feature, `luaur-vm` calls [`str_to_double`] and
//! [`str_to_hex`] directly on every target, so string→number conversion does not
//! depend on the platform's C library or on the process's numeric locale.

/// Scan a leading C `double` from `b` (the bytes of a NUL-terminated string, NUL
/// excluded). Returns `(value, consumed)` where `consumed` counts leading
/// whitespace plus the number, matching where C `strtod` leaves `endptr`.
/// `consumed == 0` means "no conversion" (C `strtod` sets `endptr == nptr`).
///
/// Decimal mantissa + optional exponent only: a `0x…` prefix consumes the leading
/// `0` and stops at `x`, so `luaO_str2d`'s hex path (`strtoul`) takes over — this
/// matches Lua built without a hex-float libc.
pub fn parse_c_double(b: &[u8]) -> (f64, usize) {
    let mut i = 0usize;
    while i < b.len() && matches!(b[i], b' ' | b'\t' | b'\n' | 0x0b | 0x0c | b'\r') {
        i += 1;
    }
    let num_start = i;
    if i < b.len() && (b[i] == b'+' || b[i] == b'-') {
        i += 1;
    }
    let mut saw_digit = false;
    while i < b.len() && b[i].is_ascii_digit() {
        i += 1;
        saw_digit = true;
    }
    if i < b.len() && b[i] == b'.' {
        i += 1;
        while i < b.len() && b[i].is_ascii_digit() {
            i += 1;
            saw_digit = true;
        }
    }
    if !saw_digit {
        return (0.0, 0); // no conversion → endptr == nptr
    }
    if i < b.len() && (b[i] == b'e' || b[i] == b'E') {
        let mut j = i + 1;
        if j < b.len() && (b[j] == b'+' || b[j] == b'-') {
            j += 1;
        }
        if j < b.len() && b[j].is_ascii_digit() {
            i = j;
            while i < b.len() && b[i].is_ascii_digit() {
                i += 1;
            }
        }
    }
    let val = core::str::from_utf8(&b[num_start..i])
        .ok()
        .and_then(|s| s.parse::<f64>().ok())
        .unwrap_or(0.0);
    (val, i)
}

/// Scan a leading base-16 integer from `b`, with the same `(value, consumed)`
/// contract as [`parse_c_double`]: leading whitespace, an optional sign, an
/// optional `0x`/`0X`, then hex digits.
///
/// This stands in for the `strtoul(s, &endptr, 16)` in `luaO_str2d`, and differs
/// from it in two ways:
///
/// - The sign applies to the result, so `-0x10` is `-16`. C negates in the
///   unsigned type, which gives 18446744073709551600.
/// - Digits accumulate in 64 bits on every target. `c_ulong` has 32 on Windows
///   and wasm32.
///
/// A value that does not fit in 64 bits saturates at `u64::MAX`, which is 2^64 as
/// an `f64`, with the sign kept. That is what `strtoul` gives where `c_ulong` has
/// 64 bits, and what C++ Luau gives for a hex literal in source.
pub fn parse_c_hex(b: &[u8]) -> (f64, usize) {
    let mut i = 0usize;
    while i < b.len() && matches!(b[i], b' ' | b'\t' | b'\n' | 0x0b | 0x0c | b'\r') {
        i += 1;
    }
    let negative = i < b.len() && b[i] == b'-';
    if i < b.len() && (b[i] == b'+' || b[i] == b'-') {
        i += 1;
    }
    // Only a prefix if a digit follows; otherwise the number is just the "0".
    if i + 2 < b.len()
        && b[i] == b'0'
        && (b[i + 1] == b'x' || b[i + 1] == b'X')
        && b[i + 2].is_ascii_hexdigit()
    {
        i += 2;
    }
    let digits_start = i;
    let mut magnitude = 0u64;
    let mut overflow = false;
    while let Some(digit) = b.get(i).and_then(|&c| (c as char).to_digit(16)) {
        overflow |= magnitude >> 60 != 0;
        magnitude = (magnitude << 4) | u64::from(digit);
        i += 1;
    }
    if i == digits_start {
        return (0.0, 0); // no conversion → endptr == nptr
    }
    let val = if overflow { u64::MAX } else { magnitude } as f64;
    (if negative { -val } else { val }, i)
}

/// [`parse_c_double`] with C `strtod`'s signature: reads the NUL-terminated
/// `nptr` and writes the first unconsumed byte to `*endptr`.
///
/// # Safety
/// `nptr` must be null or point to a NUL-terminated string; `endptr` must be null
/// or valid for a write.
pub unsafe fn str_to_double(
    nptr: *const core::ffi::c_char,
    endptr: *mut *mut core::ffi::c_char,
) -> f64 {
    scan_c_str(nptr, endptr, parse_c_double)
}

/// [`parse_c_hex`] behind the same pointer interface as [`str_to_double`].
///
/// # Safety
/// As for [`str_to_double`].
pub unsafe fn str_to_hex(
    nptr: *const core::ffi::c_char,
    endptr: *mut *mut core::ffi::c_char,
) -> f64 {
    scan_c_str(nptr, endptr, parse_c_hex)
}

/// `strtod(nptr, endptr)` for wasm (no libc on `unknown`).
#[cfg(target_arch = "wasm32")]
#[no_mangle]
pub unsafe extern "C" fn strtod(
    nptr: *const core::ffi::c_char,
    endptr: *mut *mut core::ffi::c_char,
) -> f64 {
    str_to_double(nptr, endptr)
}

unsafe fn scan_c_str(
    nptr: *const core::ffi::c_char,
    endptr: *mut *mut core::ffi::c_char,
    scan: fn(&[u8]) -> (f64, usize),
) -> f64 {
    if nptr.is_null() {
        if !endptr.is_null() {
            *endptr = nptr as *mut core::ffi::c_char;
        }
        return 0.0;
    }
    let mut len = 0usize;
    while *nptr.add(len) != 0 {
        len += 1;
    }
    let bytes = core::slice::from_raw_parts(nptr as *const u8, len);
    let (val, consumed) = scan(bytes);
    if !endptr.is_null() {
        // consumed == 0 ⇒ no conversion ⇒ endptr == nptr (C semantics).
        *endptr = (nptr as *mut core::ffi::c_char).add(consumed);
    }
    val
}

#[cfg(test)]
mod tests {
    use super::{parse_c_double, parse_c_hex, str_to_double, str_to_hex};

    fn parse(s: &str) -> (f64, usize) {
        parse_c_double(s.as_bytes())
    }

    #[test]
    fn decimal_forms() {
        assert_eq!(parse("1.5"), (1.5, 3));
        assert_eq!(parse("0"), (0.0, 1));
        assert_eq!(parse("42"), (42.0, 2));
        assert_eq!(parse(".5"), (0.5, 2));
        assert_eq!(parse("12."), (12.0, 3));
        assert_eq!(parse("-3.14"), (-3.14, 5));
        assert_eq!(parse("+7"), (7.0, 2));
    }

    #[test]
    fn exponents() {
        assert_eq!(parse("1e10"), (1e10, 4));
        assert_eq!(parse("2.5E-3"), (2.5e-3, 6));
        // trailing 'e' with no exponent digits is not consumed
        assert_eq!(parse("1.5e"), (1.5, 3));
        assert_eq!(parse("1e+"), (1.0, 1));
    }

    #[test]
    fn whitespace_and_trailing() {
        assert_eq!(parse("  42"), (42.0, 4)); // leading ws counted in consumed
        assert_eq!(parse("3.14abc"), (3.14, 4)); // stops before 'abc'
    }

    #[test]
    fn hex_prefix_stops_at_x() {
        // luaO_str2d wants strtod to consume the leading "0" and stop at 'x',
        // so its strtoul hex path can take over.
        assert_eq!(parse("0x1f"), (0.0, 1));
    }

    #[test]
    fn no_conversion() {
        // consumed == 0 ⇒ caller leaves endptr == nptr and reports failure
        assert_eq!(parse(""), (0.0, 0));
        assert_eq!(parse("abc"), (0.0, 0));
        assert_eq!(parse("   "), (0.0, 0));
        assert_eq!(parse("+"), (0.0, 0));
        assert_eq!(parse(".e5"), (0.0, 0));
    }

    #[test]
    fn hex_forms() {
        assert_eq!(parse_c_hex(b"0x1f"), (31.0, 4));
        assert_eq!(parse_c_hex(b"0XfF"), (255.0, 4));
        assert_eq!(parse_c_hex(b"1f"), (31.0, 2)); // the prefix is optional in C
        assert_eq!(parse_c_hex(b"  +0x10"), (16.0, 7));
        assert_eq!(parse_c_hex(b"0x10 "), (16.0, 4));
        assert_eq!(parse_c_hex(b"0x1p4"), (1.0, 3)); // no hex floats
        assert_eq!(parse_c_hex(b"0x1.8"), (1.0, 3));
    }

    #[test]
    fn hex_sign_is_applied_to_the_result() {
        assert_eq!(parse_c_hex(b"-0x10"), (-16.0, 5));
        assert_eq!(parse_c_hex(b"-0x100000000"), (-4294967296.0, 12));
        let (zero, consumed) = parse_c_hex(b"-0x0");
        assert_eq!((zero.to_bits(), consumed), ((-0.0f64).to_bits(), 4));
    }

    #[test]
    fn hex_accumulates_in_64_bits_then_saturates() {
        let max = u64::MAX as f64;
        assert_eq!(parse_c_hex(b"0xffffffff"), (4294967295.0, 10));
        assert_eq!(parse_c_hex(b"0x100000000"), (4294967296.0, 11));
        assert_eq!(parse_c_hex(b"0x8000000000000000"), (2f64.powi(63), 18));
        assert_eq!(parse_c_hex(b"0xffffffffffffffff"), (max, 18));
        assert_eq!(parse_c_hex(b"0x10000000000000000"), (max, 19));
        // Stays saturated however many digits follow, zeros included.
        assert_eq!(parse_c_hex(b"0x1000000000000000000000"), (max, 24));
        assert_eq!(parse_c_hex(b"-0x10000000000000000"), (-max, 20));
        // Leading zeros do not count towards the 64 bits.
        assert_eq!(parse_c_hex(b"0x00000000000000000001"), (1.0, 22));
    }

    #[test]
    fn hex_no_conversion() {
        assert_eq!(parse_c_hex(b""), (0.0, 0));
        assert_eq!(parse_c_hex(b"  "), (0.0, 0));
        assert_eq!(parse_c_hex(b"-"), (0.0, 0));
        assert_eq!(parse_c_hex(b"xyz"), (0.0, 0));
        // A prefix with no digit after it converts the "0" and stops at the 'x'.
        assert_eq!(parse_c_hex(b"0x"), (0.0, 1));
        assert_eq!(parse_c_hex(b"0xg"), (0.0, 1));
    }

    #[test]
    fn pointer_interface_sets_endptr() {
        type Convert = unsafe fn(*const core::ffi::c_char, *mut *mut core::ffi::c_char) -> f64;
        let run = |convert: Convert, s: &core::ffi::CStr| unsafe {
            let mut end = core::ptr::null_mut();
            let val = convert(s.as_ptr(), &mut end);
            (val, end.cast_const().offset_from(s.as_ptr()))
        };
        assert_eq!(run(str_to_double, c" 1.5z"), (1.5, 4));
        assert_eq!(run(str_to_double, c"abc"), (0.0, 0));
        assert_eq!(run(str_to_hex, c"-0x10z"), (-16.0, 5));
        assert_eq!(run(str_to_hex, c"z"), (0.0, 0));
        // A null endptr is allowed, as in C.
        assert_eq!(
            unsafe { str_to_double(c"2".as_ptr(), core::ptr::null_mut()) },
            2.0
        );
    }

    /// Cross-check against the platform's C library over the text where C defines
    /// the result: decimal numbers, and unsigned hex that fits `c_ulong`. The test
    /// process never calls `setlocale`, so C reads in the "C" locale.
    #[cfg(not(target_arch = "wasm32"))]
    mod c_oracle {
        use super::super::{parse_c_double, parse_c_hex};
        use core::ffi::{c_char, c_int, c_ulong};
        use std::ffi::CString;

        extern "C" {
            fn strtod(s: *const c_char, endptr: *mut *mut c_char) -> f64;
            fn strtoul(s: *const c_char, endptr: *mut *mut c_char, base: c_int) -> c_ulong;
        }

        fn c_call(
            text: &str,
            call: impl Fn(*const c_char, *mut *mut c_char) -> f64,
        ) -> (u64, usize) {
            let text = CString::new(text).unwrap();
            let mut end = core::ptr::null_mut();
            let val = call(text.as_ptr(), &mut end);
            let consumed = end as usize - text.as_ptr() as usize;
            (val.to_bits(), consumed)
        }

        #[test]
        fn decimals_match_strtod() {
            let mantissas = [
                "0",
                "1",
                "7.",
                ".5",
                "0.1",
                "9007199254740993",
                "1.7976931348623157",
                "1.7976931348623159",
                "2.2250738585072011",
                "2.2250738585072014",
                "4.9406564584124654",
                "2.4703282292062327",
                "2.4703282292062328",
                "123456789012345678901234567890",
                "0.1000000000000000055511151231257827021181583404541015625",
                "",
                ".",
            ];
            for sign in ["", "+", "-", "\t -"] {
                for mantissa in mantissas {
                    for exp in -345..=310 {
                        for tail in ["", " ", "z", "e"] {
                            let text = format!("{sign}{mantissa}e{exp}{tail}");
                            let (val, consumed) = parse_c_double(text.as_bytes());
                            let c = c_call(&text, |s, end| unsafe { strtod(s, end) });
                            assert_eq!((val.to_bits(), consumed), c, "{text:?}");
                        }
                    }
                }
            }
        }

        #[test]
        fn unsigned_hex_matches_strtoul() {
            for shift in 0..c_ulong::BITS {
                for low in [0, 1, 0x5a5a_5a5a] {
                    let n: c_ulong = (1 << shift) | (low & ((1 << shift) - 1));
                    for text in [format!("0x{n:x}"), format!(" +0X{n:X} "), format!("{n:x}z")] {
                        let (val, consumed) = parse_c_hex(text.as_bytes());
                        let c = c_call(&text, |s, end| unsafe { strtoul(s, end, 16) as f64 });
                        assert_eq!((val.to_bits(), consumed), c, "{text:?}");
                    }
                }
            }
        }
    }
}
