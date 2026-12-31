//! `--record-stats` writes its JSON through `fprintf`. The format strings and
//! the function names had no terminating NUL, so one format ran into the next
//! and the file held text fragments and values read from unrelated memory.

use core::ffi::{c_char, c_int, c_void};
use std::ffi::CString;
use std::process::Command;

use luaur_code_gen::records::function_stats::FunctionStats;
use luaur_compile_cli::functions::serialize_function_stats::serialize_function_stats;

extern "C" {
    fn fopen(path: *const c_char, mode: *const c_char) -> *mut c_void;
    fn fclose(file: *mut c_void) -> c_int;
}

/// Replaces every number with `#`.
fn without_numbers(json: &str) -> String {
    let mut out = String::new();
    let mut previous_was_number = false;
    for c in json.chars() {
        let number = c.is_ascii_digit() || (previous_was_number && c == '.');
        if !number {
            out.push(c);
        } else if !previous_was_number {
            out.push('#');
        }
        previous_was_number = number;
    }
    out
}

#[test]
fn stats_file_has_every_field_once() {
    let dir = std::env::temp_dir().join(format!("luaur-record-stats-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("input.luau"),
        "local function add(a, b)\n    return a + b\nend\nprint(add(1, 2))\n",
    )
    .unwrap();

    let output = Command::new(env!("CARGO_BIN_EXE_luaur-compile"))
        .current_dir(&dir)
        .args([
            "--null",
            "--record-stats=total",
            "--stats-file=stats.json",
            "input.luau",
        ])
        .output()
        .unwrap();
    let json = std::fs::read_to_string(dir.join("stats.json"));
    std::fs::remove_dir_all(&dir).unwrap();
    assert!(output.status.success(), "{output:?}");

    let json = json.unwrap().replace("\r\n", "\n");
    assert!(json.contains("\"lines\": 4,\n"), "{json}");
    assert_eq!(
        without_numbers(&json),
        r##"{
        "lines": #,
        "bytecode": #,
        "bytecode_instruction_count": #,
        "codegen": #,
        "read_time": #,
        "misc_time": #,
        "parse_time": #,
        "compile_time": #,
        "codegen_time": #,
        "lower_stats": {
            "total_functions": #,
            "skipped_functions": #,
            "spills_to_slot": #,
            "spills_to_restore": #,
            "max_spill_slots_used": #,
            "blocks_pre_opt": #,
            "blocks_post_opt": #,
            "max_block_instructions": #,
            "reg_alloc_errors": #,
            "lowering_errors": #,
            "block_linearization_stats": {
                "const_prop_instruction_count": #,
                "time_seconds": #
            },
            "functions": []
        }
    }"##
    );
}

#[test]
fn function_name_stops_at_its_end() {
    // Known bytes right behind the name, inside the same allocation, so that
    // reading past its end shows up every time.
    let mut name = String::from("addXYZ\0");
    name.truncate(3);
    let mut stats = FunctionStats::default();
    stats.name = name;
    stats.line = 7;

    let path = std::env::temp_dir().join(format!("luaur-fn-stats-{}.json", std::process::id()));
    let c_path = CString::new(path.to_str().unwrap()).unwrap();
    unsafe {
        let file = fopen(c_path.as_ptr(), c"w".as_ptr());
        assert!(!file.is_null());
        serialize_function_stats(file, &stats);
        assert_eq!(fclose(file), 0);
    }
    let json = std::fs::read_to_string(&path)
        .unwrap()
        .replace("\r\n", "\n");
    std::fs::remove_file(&path).unwrap();

    assert!(json.contains("\"name\": \"add\",\n"), "{json}");
    assert!(json.contains("\"line\": 7,\n"), "{json}");
}
