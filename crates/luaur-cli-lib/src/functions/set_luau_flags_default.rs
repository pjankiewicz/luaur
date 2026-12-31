use luaur_common::functions::is_analysis_flag_experimental::isAnalysisFlagExperimental;
use luaur_common::records::f_value::FValue;

/// C++ `setLuauFlagsDefault()`: turns on every stable `Luau*` flag.
///
/// Known gap: the tools call this before any flag is registered
/// (`register_bool_flags`), so it finds none and they run on the declared
/// defaults, unlike the C++ tools.
pub fn set_luau_flags_default() {
    for flag in FValue::<bool>::registered() {
        let name = flag.name();
        if name.to_bytes().starts_with(b"Luau") && !isAnalysisFlagExperimental(name.as_ptr()) {
            flag.set(true);
        }
    }
}
