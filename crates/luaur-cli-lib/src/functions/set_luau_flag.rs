use luaur_common::records::f_value::FValue;

pub fn set_luau_flag(name: &str, state: bool) {
    for flag in FValue::<bool>::registered() {
        let flag_name = flag.name().to_bytes();
        let versioned = || {
            let suffix = name.as_bytes().strip_prefix(flag_name);
            suffix == Some(flag.version().to_string().as_bytes())
        };

        if name.as_bytes() == flag_name || (flag.version() != 0 && versioned()) {
            flag.set(state);
            return;
        }
    }

    eprintln!("Warning: unrecognized flag '{}'.", name);
}
