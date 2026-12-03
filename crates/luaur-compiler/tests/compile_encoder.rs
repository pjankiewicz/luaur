//! Regression test for issue #43: `compile`'s encoder is optional (C++
//! `BytecodeEncoder* encoder = nullptr`). `None` must mean "no encoder" (it
//! used to become a null `&mut dyn`), and a supplied encoder must actually run.

use std::cell::Cell;
use std::rc::Rc;

/// Flips every instruction word and counts how many words it saw.
struct FlipEncoder {
    words: Rc<Cell<usize>>,
}

impl luaur_bytecode::records::bytecode_encoder::BytecodeEncoder for FlipEncoder {
    fn encode(&mut self, data: &mut [u32]) {
        self.words.set(self.words.get() + data.len());
        for word in data.iter_mut() {
            *word = !*word;
        }
    }
}

#[test]
fn compiler_compile_encoder() {
    use luaur_ast::records::parse_options::ParseOptions;
    use luaur_compiler::functions::compile::compile;
    use luaur_compiler::records::compile_options::CompileOptions;

    let source = "local a = ... return a + 1".to_string();
    let options = CompileOptions::default();
    let parse_options = ParseOptions::default();

    let plain = compile(&source, &options, &parse_options, None);
    let plain_again = compile(&source, &options, &parse_options, None);
    assert_ne!(plain.as_bytes()[0], 0, "plain compile should succeed");
    assert_eq!(plain, plain_again, "no-encoder output is deterministic");

    let words = Rc::new(Cell::new(0));
    let encoder = FlipEncoder {
        words: words.clone(),
    };
    let encoded = compile(&source, &options, &parse_options, Some(Box::new(encoder)));
    assert_ne!(encoded.as_bytes()[0], 0, "encoded compile should succeed");

    // The encoder was called and its transform is visible in the blob.
    assert!(words.get() > 0, "encoder was never invoked");
    assert_eq!(plain.len(), encoded.len(), "flipping words keeps the size");
    assert_ne!(
        plain, encoded,
        "encoder output must differ from the plain blob"
    );
}
