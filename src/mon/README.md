# Mycel Object Notation (`mon`)

Welcome to the `mon` library, the core component for handling Mycel Object Notation (`.mon`) files within the Mycel ecosystem. This document serves as a guide for both users and contributors.

## Philosophy

The design of `mon` is guided by a few core principles:

1.  **Ergonomic & Maintainable**: `mon` is a strict superset of JSON, enhanced with features like comments (`//`), trailing commas, and unquoted keys to make it more comfortable for humans to write and maintain.
2.  **Declarative & Static**: It is a data definition language, not a programming language. It contains no executable logic. All features are resolved at compile-time by a dedicated, secure parser.
3.  **Compositional**: `mon` is designed to build complex data structures from smaller, reusable, and modular parts using a powerful import and anchoring system.
4.  **Safe & Sandboxed**: The language itself has no I/O or computational capabilities. All file access and data resolution is orchestrated by the `Resolver`, ensuring that parsing a `.mon` file has no side effects.

---

## Quick Start

The easiest way to parse a `.mon` file or string is to use the `Parser`.

```rust
use mycelc::mon::parser::Parser;

fn main() {
    let source = r#"
    {
        key: "value",
        // Numbers, booleans, and null are supported
        number: 123,
        is_valid: on,
        nothing: null,
    }
    "#;

    let mut parser = Parser::new(source);
    let result = parser.parse_document();

    assert!(result.is_ok());
    println!("{:#?}", result.unwrap());
}
```

---

## For Contributors: The `mon` Crate

This section provides a high-level overview of the internal structure of the `mon` library.

### Module Overview

-   **`lexer.rs`**: Contains the `Lexer`, which performs lexical analysis on the source string. It is a hand-written, iterator-based lexer that is responsible for tokenizing the input according to the `mon` grammar. It correctly handles whitespace, comments, and all literal/symbol tokens.

-   **`ast.rs`**: Defines the Abstract Syntax Tree (AST) for the `mon` language. The core components are `MonDocument`, `MonValue`, and `MonValueKind`. These structs and enums represent the hierarchical structure of a parsed document in a strongly-typed way.

-   **`parser.rs`**: Contains the `Parser`, a recursive descent parser that consumes the token stream from the `Lexer` and produces a `MonDocument` AST. It is responsible for enforcing the grammatical rules of the language, such as the structure of objects, arrays, and expressions.

-   **`resolver.rs`**: Contains the `Resolver`, which is the high-level orchestrator. It manages the process of loading, parsing, and resolving a graph of `.mon` files. See the compilation flow below for more details.

### The Compilation Flow

When resolving a `.mon` file, the library follows these steps:

1.  A root file path is passed to the `Resolver`.
2.  The `Resolver` checks a cache to see if this file has already been processed. If so, the cached AST is returned.
3.  If not cached, the `Resolver` checks an import stack to detect circular dependencies. If a cycle is found, it returns an error.
4.  The file is read from disk, and its contents are passed to the `Lexer`.
5.  The `Parser` consumes the `Lexer`'s tokens to build a "raw" AST for the file.
6.  The `Resolver` inspects the new AST for any `MonValueKind::Import` nodes.
7.  For each import, the `Resolver` recursively calls itself with the new file path, repeating this process for all dependencies.
8.  Once a file and all its dependencies are successfully resolved without cycles, its AST is placed in the cache.
9.  The final result is an `Arc<MonDocument>` for the root file, with the `Resolver` now holding a cache of all discovered dependencies.

### Error Handling

The `mon` library uses the `miette` crate for rich, graphical diagnostics. Errors are defined in each module (`LexerError`, `ParseError`, `ResolverError`) and are designed to be composed. The `Resolver` is responsible for catching errors from all stages (I/O, lexing, parsing) and wrapping them in a `miette::Report` that can be beautifully printed to the console.

### Running Tests

Tests are critical to this library. We use `insta` for snapshot testing of the lexer and parser.

-   To run all tests, use: `cargo test`
-   If you make a change that intentionally alters the output of the lexer or parser, the snapshot tests will fail. To review and accept these changes, run: `INSTA_ACCEPT=1 cargo test`
