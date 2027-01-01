//! Port of `src/check-dependency-types.ts`.
//!
//! The dependency check result schema is implemented by [`crate::port::check_dependency`];
//! this module keeps the shared schema version constant at its TypeScript module path.

pub use crate::port::check_dependency::CHECK_SCHEMA_VERSION;
