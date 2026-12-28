//! `pure-strtod` must read numbers the same way whatever numeric locale the
//! host program sets. C `strtod` does not: under a decimal-comma locale it
//! stops at the '.' of "1.5".
//!
//! `setlocale` changes the whole process, so this lives in a test binary of its
//! own with a single test. A machine without a decimal-comma locale (many
//! minimal Linux installs) cannot run the check; the test says so and passes.
#![cfg(all(
    feature = "pure-strtod",
    any(target_os = "linux", target_os = "macos", windows)
))]

use core::ffi::{c_char, c_int, CStr};
use luaur_rt::Lua;

extern "C" {
    fn setlocale(category: c_int, locale: *const c_char) -> *mut c_char;
    fn strtod(s: *const c_char, endptr: *mut *mut c_char) -> f64;
}

#[cfg(target_os = "linux")]
const LC_NUMERIC: c_int = 1;
#[cfg(not(target_os = "linux"))]
const LC_NUMERIC: c_int = 4;

const DECIMAL_COMMA_LOCALES: [&CStr; 5] = [
    c"de_DE.UTF-8",
    c"de_DE.utf8",
    c"de_DE",
    c"fr_FR.UTF-8",
    c"de-DE",
];

#[test]
fn numbers_do_not_follow_the_process_locale() {
    // The C library itself confirms that the locale took effect.
    let comma_is_active = DECIMAL_COMMA_LOCALES.iter().any(|name| unsafe {
        !setlocale(LC_NUMERIC, name.as_ptr()).is_null()
            && strtod(c"1,5".as_ptr(), core::ptr::null_mut()) == 1.5
    });
    if !comma_is_active {
        eprintln!("skipped: no decimal-comma locale is installed");
        return;
    }

    let result = Lua::new()
        .load(
            r#"
            assert(tonumber("1.5") == 1.5)
            assert("1.5" + 0 == 1.5)
            assert(tonumber("2.5e-3") == 0.0025)
            assert(tonumber("1,5") == nil)
            "#,
        )
        .exec();
    unsafe { setlocale(LC_NUMERIC, c"C".as_ptr()) };
    result.unwrap();
}
