//! Scaffold for `src/fix/kit/network-guard.ts`.

const SOURCE: &str = "src/fix/kit/network-guard.ts";

/// ```typescript
/// blockNetwork(): () => void
/// ```
pub fn block_network() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "blockNetwork")
}

/// ```typescript
/// deny(): never
/// ```
pub fn block_network_deny() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "deny")
}

/// ```typescript
/// check(module: string): void
/// ```
pub fn block_network_check(_module_1: &str) -> crate::StubResult<()> {
    crate::stub(SOURCE, "check")
}

/// ```typescript
/// resolve(specifier, context, nextResolve)
/// ```
pub fn block_network_resolve(
    _specifier_1: &serde_json::Value,
    _context_2: &serde_json::Value,
    _next_resolve_3: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "resolve")
}

/// ```typescript
/// value(module: string)
/// ```
pub fn block_network_value(_module_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "value")
}

/// ```typescript
/// callback_33_10()
/// ```
pub fn block_network_callback_33_10() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_33_10")
}
