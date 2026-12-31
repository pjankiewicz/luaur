//! A Rust `String` is not NUL-terminated, so handing its `as_ptr()` to code that
//! reads a C string runs past the end of the buffer. Usually the next byte is
//! zero and nobody notices; on Windows CI it once was not, and the
//! `DeprecatedGlobal` lint suggested `waitZ\u{1}` instead of `wait`.
//!
//! These tests make that read visible every time: [`with_visible_tail`] builds
//! strings whose spare capacity holds known bytes, so an unterminated read
//! returns `<name>XYZ` without leaving the allocation.

use alloc::string::String;
use alloc::sync::Arc;
use alloc::vec::Vec;
use alloc::{format, vec};
use core::ffi::CStr;

use luaur_ast::records::allocator::Allocator;
use luaur_ast::records::ast_name::AstName;
use luaur_ast::records::ast_name_table::AstNameTable;
use luaur_ast::records::ast_type_pack_generic::AstTypePackGeneric;
use luaur_ast::records::ast_type_reference::AstTypeReference;
use luaur_ast::records::location::Location;
use luaur_ast::records::parse_options::ParseOptions;
use luaur_ast::records::parser::Parser;
use luaur_config::enums::code::Code;
use luaur_config::records::lint_options::LintOptions;

use crate::functions::lint::lint;
use crate::records::binding::Binding;
use crate::records::scope::Scope;
use crate::records::symbol::Symbol;
use crate::records::type_function::TypeFunction;
use crate::records::type_function_context::TypeFunctionContext;
use crate::records::type_function_instance_type::TypeFunctionInstanceType;
use crate::records::type_function_instance_type_pack::TypeFunctionInstanceTypePack;
use crate::records::type_function_reduction_result::TypeFunctionReductionResult;
use crate::records::type_pack_function::TypePackFunction;
use crate::records::type_pack_rehydration_visitor::TypePackRehydrationVisitor;
use crate::records::type_rehydration_options::TypeRehydrationOptions;
use crate::records::type_rehydration_visitor::TypeRehydrationVisitor;
use crate::type_aliases::synthetic_names::SyntheticNames;
use crate::type_aliases::type_id::TypeId;
use crate::type_aliases::type_pack_id::TypePackId;

/// `text` as a `String` with `XYZ\0` right behind its last byte.
fn with_visible_tail(text: &str) -> String {
    let mut s = format!("{text}XYZ\0");
    s.truncate(text.len());

    // Negative control: treating this buffer as a C string gives the wrong
    // text, so a caller that forgets the terminator cannot pass by luck.
    let raw = unsafe { CStr::from_ptr(s.as_mut_vec().as_ptr().cast()) };
    assert_eq!(raw.to_str(), Ok(format!("{text}XYZ").as_str()));
    assert_eq!(s, text);

    s
}

fn text_of(name: AstName) -> String {
    unsafe { CStr::from_ptr(name.value) }
        .to_string_lossy()
        .into_owned()
}

fn never_reduced(
    _: TypeId,
    _: Vec<TypeId>,
    _: Vec<TypePackId>,
    _: *mut TypeFunctionContext,
) -> TypeFunctionReductionResult {
    unreachable!("rehydration does not reduce type functions")
}

/// Lints `Wait(5)` with `Wait` registered as a deprecated global.
fn deprecated_wait_warning(suggestion: String) -> String {
    let mut names = AstNameTable::new();
    let mut allocator = Allocator::allocator();
    let source = "Wait(5)";
    let parsed = Parser::parse(
        source,
        source.len(),
        &mut names,
        &mut allocator,
        ParseOptions::default(),
    );
    assert!(parsed.errors.is_empty());

    let mut scope = Scope::scope_type_pack_id(core::ptr::null());
    scope.bindings.insert(
        Symbol::from_global(names.get(c"Wait".as_ptr())),
        Binding {
            type_id: core::ptr::null(),
            location: Location::default(),
            deprecated: true,
            deprecated_suggestion: suggestion,
            documentation_symbol: None,
        },
    );

    let mut options = LintOptions::default();
    options.enable_warning(Code::Code_DeprecatedGlobal);

    let warnings = lint(
        parsed.root.cast(),
        &names,
        &Arc::new(scope),
        core::ptr::null(),
        &[],
        &options,
    );
    assert_eq!(warnings.len(), 1, "{warnings:?}");
    warnings[0].text.clone()
}

#[test]
fn deprecated_global_suggestion_stops_at_its_end() {
    assert_eq!(
        deprecated_wait_warning(with_visible_tail("wait")),
        "Global 'Wait' is deprecated, use 'wait' instead"
    );
}

#[test]
fn deprecated_global_without_suggestion_has_no_replacement_text() {
    assert_eq!(
        deprecated_wait_warning(String::new()),
        "Global 'Wait' is deprecated"
    );
}

#[test]
fn rehydrated_type_function_name_stops_at_its_end() {
    let function = TypeFunction {
        name: with_visible_tail("keyof"),
        reducer: never_reduced,
        can_reduce_generics: false,
    };
    let instance = TypeFunctionInstanceType::new_with_args(&function, vec![]);

    let mut allocator = Allocator::allocator();
    let mut synthetic_names = SyntheticNames::new(core::ptr::null());
    let mut visitor = TypeRehydrationVisitor::type_rehydration_visitor_type_rehydration_visitor(
        &mut allocator,
        &mut synthetic_names,
        &TypeRehydrationOptions::default(),
    );

    let reference = visitor.operator_call_18(&instance) as *mut AstTypeReference;
    assert_eq!(text_of(unsafe { (*reference).name }), "keyof");
}

#[test]
fn rehydrated_type_pack_function_name_stops_at_its_end() {
    let function = TypePackFunction {
        name: with_visible_tail("packof"),
        reducer: never_reduced,
        can_reduce_generics: false,
    };
    let instance = TypeFunctionInstanceTypePack {
        function: &function,
        typeArguments: vec![],
        packArguments: vec![],
    };

    let mut allocator = Allocator::allocator();
    let mut synthetic_names = SyntheticNames::new(core::ptr::null());
    let mut type_visitor =
        TypeRehydrationVisitor::type_rehydration_visitor_type_rehydration_visitor(
            &mut allocator,
            &mut synthetic_names,
            &TypeRehydrationOptions::default(),
        );
    let visitor =
        TypePackRehydrationVisitor::type_pack_rehydration_visitor_type_pack_rehydration_visitor(
            &mut allocator,
            &mut synthetic_names,
            &mut type_visitor,
        );

    let generic = visitor.operator_call_6(&instance) as *mut AstTypePackGeneric;
    assert_eq!(text_of(unsafe { (*generic).generic_name }), "packof");
}
