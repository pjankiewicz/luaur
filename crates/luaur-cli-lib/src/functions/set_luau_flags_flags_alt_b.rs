use core::ffi::c_char;

use crate::functions::set_luau_flag::set_luau_flag;
use crate::functions::set_luau_flags_flags::set_luau_flags_bool;
use luaur_common::functions::register_bool_flags::register_bool_flags;

pub fn set_luau_flags_c_char(list: *const c_char) {
    if list.is_null() {
        return;
    }

    // Registered here and not at startup, where `set_luau_flags_default` would
    // then switch the defaults of every tool.
    register_bool_flags();

    let list = unsafe { core::ffi::CStr::from_ptr(list).to_string_lossy() };
    let mut rest: &str = &list;

    while !rest.is_empty() {
        let (element, tail) = rest.split_once(',').unwrap_or((rest, ""));

        if let Some((key, value)) = element.split_once('=') {
            match value {
                "true" | "True" => set_luau_flag(key, true),
                "false" | "False" => set_luau_flag(key, false),
                _ => eprintln!(
                    "Warning: unrecognized value '{}' for flag '{}'.",
                    value, key
                ),
            }
        } else {
            match element {
                "true" | "True" => set_luau_flags_bool(true),
                "false" | "False" => set_luau_flags_bool(false),
                _ => set_luau_flag(element, true),
            }
        }

        rest = tail;
    }
}
