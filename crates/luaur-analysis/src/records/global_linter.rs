use crate::type_aliases::type_id::TypeId;
use alloc::ffi::CString;

/// C++ `LintContext::Global` (`Analysis/src/Linter.cpp:22`).
///
/// ```cpp
/// struct Global
/// {
///     TypeId type = nullptr;
///     std::optional<const char*> deprecated;
/// };
/// ```
///
/// C++ borrows `Binding::deprecatedSuggestion.c_str()`. A Rust `String` has no
/// terminator to borrow, so this owns a NUL-terminated copy. An empty string
/// means deprecated without a suggested replacement.
#[derive(Debug, Clone)]
pub struct Global {
    pub(crate) r#type: TypeId,
    pub(crate) deprecated: Option<CString>,
}

impl Default for Global {
    fn default() -> Self {
        Self {
            r#type: core::ptr::null(),
            deprecated: None,
        }
    }
}
