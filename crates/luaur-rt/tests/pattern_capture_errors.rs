//! Error text for bad captures in Lua patterns (`VM/src/lstrlib.cpp`). The
//! invalid-index error used to consist of the bare number.

use luaur_rt::Lua;

fn error_of(call: &str) -> String {
    let script = format!("local ok, message = pcall({call}) assert(not ok) return message");
    let message: String = Lua::new().load(script).eval().unwrap();
    message
}

#[test]
fn bad_captures_name_the_problem() {
    for (call, expected) in [
        ("string.find, 'a', '%1'", "invalid capture index %1"),
        ("string.find, 'aa', '(a)%2'", "invalid capture index %2"),
        ("string.gsub, 'a', 'a', '%2'", "invalid capture index"),
        ("string.find, 'a', '(a'", "unfinished capture"),
        ("string.match, 'a', 'a)'", "invalid pattern capture"),
    ] {
        let message = error_of(call);
        assert!(message.contains(expected), "{call}: {message}");
    }
}
