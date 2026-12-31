//! `luaC_dump` writes the heap as JSON through `fprintf`. The string and
//! userdata entries passed format strings without a terminating NUL, and the
//! string entry closed with one quote too many.

use core::ffi::{c_char, c_int, c_void};
use std::ffi::CString;

use luaur_vm::functions::lua_c_dump::luaC_dump;
use luaur_vm::functions::lua_close::lua_close;
use luaur_vm::functions::lua_createtable::lua_createtable;
use luaur_vm::functions::lua_l_newstate::lua_l_newstate;
use luaur_vm::functions::lua_newuserdatatagged::lua_newuserdatatagged;
use luaur_vm::functions::lua_pushstring::lua_pushstring;
use luaur_vm::functions::lua_setmetatable::lua_setmetatable;

extern "C" {
    fn fopen(path: *const c_char, mode: *const c_char) -> *mut c_void;
    fn fclose(file: *mut c_void) -> c_int;
}

/// Replaces every run of digits (and hex addresses) with `#`.
fn without_numbers(line: &str) -> String {
    let mut out = String::new();
    let mut in_number = false;
    for c in line.chars() {
        let continues = in_number && c.is_ascii_alphanumeric();
        if c.is_ascii_digit() || continues {
            if !in_number {
                out.push('#');
            }
            in_number = true;
        } else {
            in_number = false;
            out.push(c);
        }
    }
    out
}

#[test]
fn string_and_userdata_entries_are_well_formed() {
    let path = std::env::temp_dir().join(format!("luaur-heap-dump-{}.json", std::process::id()));
    let c_path = CString::new(path.to_str().unwrap()).unwrap();

    unsafe {
        let l = lua_l_newstate();
        lua_pushstring(l, c"heap dump probe".as_ptr());
        lua_newuserdatatagged(l, 42, 77);
        lua_newuserdatatagged(l, 42, 78);
        lua_createtable(l, 0, 0);
        lua_setmetatable(l, -2);

        let file = fopen(c_path.as_ptr(), c"w".as_ptr());
        assert!(!file.is_null());
        luaC_dump(l, file, None);
        assert_eq!(fclose(file), 0);
        lua_close(l);
    }

    let dump = std::fs::read_to_string(&path).unwrap();
    std::fs::remove_file(&path).unwrap();

    let entry = |needle: &str| {
        let line = dump.lines().find(|line| line.contains(needle));
        let line = line.unwrap_or_else(|| panic!("no entry with {needle} in:\n{dump}"));
        let (_address, entry) = line.split_once(':').unwrap();
        without_numbers(entry)
    };

    assert_eq!(
        entry("heap dump probe"),
        r#"{"type":"string","cat":#,"size":#,"data":"heap dump probe"},"#
    );
    assert_eq!(
        entry(r#""tag":77"#),
        r#"{"type":"userdata","cat":#,"size":#,"tag":#},"#
    );
    assert_eq!(
        entry(r#""tag":78"#),
        r##"{"type":"userdata","cat":#,"size":#,"tag":#,"metatable":"#"},"##
    );

    // Every string on the heap, not just the probe, closes its entry once.
    for line in dump.lines().filter(|l| l.contains(r#""type":"string""#)) {
        assert!(
            line.ends_with("\"},") && !line.ends_with("\"}\","),
            "{line}"
        );
    }
}
