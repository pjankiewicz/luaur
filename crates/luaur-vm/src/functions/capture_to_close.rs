use crate::macros::cap_unfinished::CAP_UNFINISHED;
use crate::macros::lua_l_error::luaL_error;
use crate::records::match_state::MatchState;
use core::ffi::c_int;

pub(crate) unsafe fn capture_to_close(ms: *mut MatchState) -> c_int {
    let mut level = (*ms).level;
    level -= 1;
    while level >= 0 {
        if (*ms).capture[level as usize].len == CAP_UNFINISHED as isize {
            return level;
        }
        level -= 1;
    }

    luaL_error!((*ms).L, "invalid pattern capture");

    // lua_l_error_l is l_noret (longjmp), but Rust needs a return value to satisfy the signature.
    -1
}
