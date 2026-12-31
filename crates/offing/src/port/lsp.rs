//! Scaffold for `src/lsp.ts`.

const SOURCE: &str = "src/lsp.ts";

/// ```typescript
/// isEntryPoint(): boolean
/// ```
pub fn is_entry_point() -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isEntryPoint")
}

pub mod diagnostics;

pub mod documents;

pub mod features;

pub mod protocol;

pub mod server;
