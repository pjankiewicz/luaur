use crate::macros::cap_unfinished::CAP_UNFINISHED;
use crate::macros::lua_l_error::luaL_error;
use crate::records::match_state::MatchState;
use core::ffi::c_int;

pub(crate) unsafe fn check_capture(ms: *mut MatchState, mut l: c_int) -> c_int {
    l -= '1' as c_int;
    if l < 0 || l >= (*ms).level || (*ms).capture[l as usize].len == CAP_UNFINISHED as isize {
        luaL_error!((*ms).L, "invalid capture index %{}", l + 1);
    }
    l
}
