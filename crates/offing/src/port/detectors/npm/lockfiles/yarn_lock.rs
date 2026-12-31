//! Scaffold for `src/detectors/npm/lockfiles/yarn-lock.ts`.

const SOURCE: &str = "src/detectors/npm/lockfiles/yarn-lock.ts";

/// ```typescript
/// packageNameFromYarnSelector(selector: string): string | undefined
/// ```
pub fn package_name_from_yarn_selector(_selector_1: &str) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "packageNameFromYarnSelector")
}

/// ```typescript
/// parseYarnLock(contents: string, { versions: target, graph }: LockData): void
/// ```
pub fn parse_yarn_lock(_contents_1: &str, _binding_2: &serde_json::Value) -> crate::StubResult<()> {
    crate::stub(SOURCE, "parseYarnLock")
}

/// ```typescript
/// callback_20_17(name): name is string
/// ```
pub fn parse_yarn_lock_callback_20_17(_name_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "callback_20_17")
}
