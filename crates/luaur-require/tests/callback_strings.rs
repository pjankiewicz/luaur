//! The require callbacks take C strings. `RuntimeNavigationContext`'s own
//! methods passed them `str::as_ptr()`, which has no terminating NUL.

use core::ffi::{c_char, c_void, CStr};

use luaur_require::enums::luarequire_navigate_result::{
    luarequire_NavigateResult, NAVIGATE_SUCCESS,
};
use luaur_require::enums::navigate_result::NavigateResult;
use luaur_require::records::luarequire_configuration::luarequire_Configuration;
use luaur_require::records::runtime_navigation_context::RuntimeNavigationContext;
use luaur_vm::functions::lua_close::lua_close;
use luaur_vm::functions::lua_l_newstate::lua_l_newstate;

unsafe extern "C" fn record(
    _l: *mut c_void,
    ctx: *mut c_void,
    text: *const c_char,
) -> luarequire_NavigateResult {
    let seen = &mut *(ctx as *mut Vec<String>);
    seen.push(CStr::from_ptr(text).to_str().unwrap().to_owned());
    NAVIGATE_SUCCESS
}

/// `text` with `XYZ\0` right behind it, so that reading past its end shows.
fn with_visible_tail(text: &str) -> String {
    format!("{text}XYZ\0")
}

#[test]
fn callbacks_receive_exactly_the_given_text() {
    let mut config = luarequire_Configuration {
        is_require_allowed: None,
        reset: Some(record),
        jump_to_alias: Some(record),
        to_alias_override: Some(record),
        to_alias_fallback: Some(record),
        to_parent: None,
        to_child: Some(record),
        is_module_present: None,
        get_chunkname: None,
        get_loadname: None,
        get_cache_key: None,
        get_config_status: None,
        get_alias: None,
        get_config: None,
        get_luau_config_timeout: None,
        load: None,
    };
    let mut seen: Vec<String> = Vec::new();
    let l = lua_l_newstate();

    let mut chunkname = with_visible_tail("chunk");
    chunkname.truncate("chunk".len());
    let mut context = RuntimeNavigationContext::new(
        &mut config,
        l.cast(),
        (&mut seen as *mut Vec<String>).cast(),
        chunkname,
    );

    let results = [
        context.reset_to_requirer(),
        context.jump_to_alias(&with_visible_tail("path")[..4]),
        context.to_alias_override(&with_visible_tail("over")[..4]),
        context.to_alias_fallback(&with_visible_tail("fall")[..4]),
        context.to_child(&with_visible_tail("child")[..5]),
        // C strings cannot carry a NUL, so such a name cannot be found.
        context.to_child("a\0b"),
    ];
    drop(context);
    unsafe { lua_close(l) };

    assert_eq!(seen, ["chunk", "path", "over", "fall", "child"]);
    assert_eq!(results[..5], [NavigateResult::Success; 5]);
    assert_eq!(results[5], NavigateResult::NotFound);
}
