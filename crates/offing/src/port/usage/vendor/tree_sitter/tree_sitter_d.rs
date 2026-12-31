//! Port note for `src/usage/vendor/tree-sitter/tree-sitter.d.ts`.
//!
//! The TypeScript file only contains ambient type declarations for the vendored WebAssembly
//! tree-sitter runtime; it has no runtime code to port. The Rust runtime boundary lives in
//! `crate::port::usage::tree_sitter`, and the native parser prerequisite is recorded in decision
//! 0153 and reported alongside this package.
