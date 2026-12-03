#[cfg(test)]
#[test]
fn compiler_compile_bytecode() {
    use luaur_ast::records::parse_options::ParseOptions;
    use luaur_compiler::functions::compile::compile;
    use luaur_compiler::records::compile_options::CompileOptions;

    // This is a coverage test, it just exercises bytecode dumping for correct and malformed code
    let options = CompileOptions::default();
    let parse_options = ParseOptions::default();

    let _ = compile(&"return 5".to_string(), &options, &parse_options, None);
    let _ = compile(
        &"this is not valid lua, right?".to_string(),
        &options,
        &parse_options,
        None,
    );
}
