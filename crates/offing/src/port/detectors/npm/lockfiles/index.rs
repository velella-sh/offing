//! Port of `src/detectors/npm/lockfiles/index.ts`.

use crate::port::detectors::npm::lockfiles::bun_lock::parse_bun_lock;
use crate::port::detectors::npm::lockfiles::package_lock::parse_package_lock;
use crate::port::detectors::npm::lockfiles::pnpm_lock::parse_pnpm_lock;
use crate::port::detectors::npm::lockfiles::shared::{LockData, empty_lock_data};
use crate::port::detectors::npm::lockfiles::yarn_lock::parse_yarn_lock;
use crate::port::detectors::package_support::resolve_path;
use crate::port::detectors::read_optional::read_optional;
use crate::port::required::CoreResult;

pub const NPM_LOCKFILES: [&str; 5] = [
    "package-lock.json",
    "npm-shrinkwrap.json",
    "pnpm-lock.yaml",
    "yarn.lock",
    "bun.lock",
];

pub fn parse_lock_contents(lockfiles: &[Option<String>]) -> CoreResult<LockData> {
    let mut resolved = empty_lock_data();
    let get = |index: usize| {
        lockfiles
            .get(index)
            .and_then(|value| value.as_deref())
            .filter(|value| !value.is_empty())
    };
    if let Some(contents) = get(0) {
        parse_package_lock(contents, &mut resolved)?;
    }
    if let Some(contents) = get(1) {
        parse_package_lock(contents, &mut resolved)?;
    }
    if let Some(contents) = get(2) {
        parse_pnpm_lock(contents, &mut resolved);
    }
    if let Some(contents) = get(3) {
        parse_yarn_lock(contents, &mut resolved);
    }
    if let Some(contents) = get(4) {
        parse_bun_lock(contents, &mut resolved);
    }
    Ok(resolved)
}

pub fn collect_lock_data(root: &str) -> CoreResult<LockData> {
    let mut lockfiles = Vec::with_capacity(NPM_LOCKFILES.len());
    for name in NPM_LOCKFILES {
        lockfiles.push(read_optional(&resolve_path(root, &[name]))?);
    }
    parse_lock_contents(&lockfiles)
}
