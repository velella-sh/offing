//! Scaffold for `src/test-runners/profiles.ts`.

const SOURCE: &str = "src/test-runners/profiles.ts";

/// ```typescript
/// isProfile(name: string): name is Profile
/// ```
pub fn is_profile(_name_1: &str) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isProfile")
}
