//! Port of `src/commands/internal/remote-scan.ts`.

use std::collections::HashSet;

use regex::Regex;

use crate::port::codeowners::CODEOWNERS_LOCATIONS;
use crate::port::fleet::git::is_missing_git;
use crate::port::fleet::host::FleetSelection;
use crate::port::fleet::remote::{fetch_public_tree, valid_repository_path};
use crate::port::required::{CoreResult, JsError};

/// ```typescript
/// isRemoteRepository(target: string): Promise<boolean>
/// ```
pub fn is_remote_repository(target: &str) -> bool {
    let pattern =
        Regex::new(r"^[A-Za-z0-9][A-Za-z0-9-]*/[A-Za-z0-9_.-]+$").expect("owner/repo regex");
    if !pattern.is_match(target) || !valid_repository_path(target) {
        return false;
    }
    match std::fs::metadata(target) {
        Ok(_) => false,
        Err(error) => error.kind() == std::io::ErrorKind::NotFound,
    }
}

/// ```typescript
/// detectorSelection(): Promise<FleetSelection>
/// ```
pub fn detector_selection() -> CoreResult<FleetSelection> {
    Err(JsError::error(
        "deferred: src/detector-inputs.ts selection is not wired yet",
    ))
}

pub fn detector_selection_with(base: &FleetSelection) -> FleetSelection {
    let owners: HashSet<String> = CODEOWNERS_LOCATIONS
        .iter()
        .map(|location| (*location).to_owned())
        .collect();
    let mut patterns: Vec<String> = base.patterns.clone();
    for location in CODEOWNERS_LOCATIONS {
        let pattern = format!("/{location}");
        if !patterns.contains(&pattern) {
            patterns.push(pattern);
        }
    }
    let base = base.clone();
    FleetSelection::new(patterns, move |file| {
        base.includes(file) || owners.contains(file)
    })
}

fn temporary_directory() -> CoreResult<String> {
    use std::sync::atomic::{AtomicU64, Ordering};
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let count = COUNTER.fetch_add(1, Ordering::SeqCst);
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_nanos())
        .unwrap_or(0);
    let path = std::env::temp_dir().join(format!(
        "offing-remote-{}-{count}-{nanos}",
        std::process::id()
    ));
    std::fs::create_dir_all(&path).map_err(|error| JsError::error(error.to_string()))?;
    Ok(path.to_string_lossy().into_owned())
}

fn fleet_error(message: String) -> JsError {
    JsError::new("FleetHostError", message)
}

/// ```typescript
/// withRemoteRepository<T>(name: string, use: (directory: string) => Promise<T>, origin?: string): Promise<T>
/// ```
pub fn with_remote_repository_with<T, F>(
    name: &str,
    selection: &FleetSelection,
    origin: Option<&str>,
    use_repository: F,
) -> CoreResult<T>
where
    F: FnOnce(&str) -> CoreResult<T>,
{
    let directory = temporary_directory()?;
    let result = (|| -> CoreResult<T> {
        if let Err(error) = fetch_public_tree(name, &directory, selection, origin) {
            let message = if is_missing_git(&error) {
                format!("Scanning {name} needs git on PATH.")
            } else {
                format!(
                    "No local path {name}, and github.com/{name} could not be fetched. Check the name; only public repositories work."
                )
            };
            return Err(fleet_error(message));
        }
        use_repository(&directory)
    })();
    let _ = std::fs::remove_dir_all(&directory);
    result
}

pub fn with_remote_repository<T, F>(
    name: &str,
    use_repository: F,
    origin: Option<&str>,
) -> CoreResult<T>
where
    F: FnOnce(&str) -> CoreResult<T>,
{
    let selection = detector_selection()?;
    with_remote_repository_with(name, &selection, origin, use_repository)
}
