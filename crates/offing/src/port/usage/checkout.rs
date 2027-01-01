//! Port of `src/usage/checkout.ts`.

const IGNORED_SEGMENTS: [&str; 4] = ["vendor", "fixtures", "__fixtures__", "testdata"];

/// Dependency checkouts and fixture trees are not the project's own source.
pub fn checkout_source_ignored(path: &str) -> bool {
    path.split('/')
        .any(|segment| IGNORED_SEGMENTS.contains(&segment))
}
