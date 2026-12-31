#[allow(unused_macros)]
macro_rules! WRITE_PAIR_STRING {
    ($fp:expr, $stats:expr, $indent:expr, $name:ident, $format:expr) => {
        libc::fprintf(
            $fp,
            concat!($indent, "\"", stringify!($name), "\": ", $format, "\0").as_ptr()
                as *const core::ffi::c_char,
            std::ffi::CString::new($stats.$name.replace('\0', ""))
                .unwrap_or_default()
                .as_ptr(),
        )
    };
}

pub(crate) use WRITE_PAIR_STRING;
