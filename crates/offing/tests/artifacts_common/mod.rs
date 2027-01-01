#![allow(dead_code)]

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use offing::port::campaign::document::schema::{SchemaSet, first_error};
use serde_json::Value;

fn schema_set() -> SchemaSet {
    SchemaSet::new(&[
        (
            "scan.v1.schema.json",
            include_str!("../../../../schemas/scan.v1.schema.json"),
        ),
        (
            "check.v1.schema.json",
            include_str!("../../../../schemas/check.v1.schema.json"),
        ),
        (
            "inventory.v1.schema.json",
            include_str!("../../../../schemas/inventory.v1.schema.json"),
        ),
        (
            "check-snippet.v1.schema.json",
            include_str!("../../../../schemas/check-snippet.v1.schema.json"),
        ),
        (
            "drift.v1.schema.json",
            include_str!("../../../../schemas/drift.v1.schema.json"),
        ),
    ])
}

/// Asserts that an emitted JSON value validates against a packaged Offing schema.
pub fn assert_schema(name: &str, value: &Value) {
    let schemas = schema_set();
    let schema = schemas
        .root(name)
        .unwrap_or_else(|| panic!("missing schema {name}"));
    if let Some(error) = first_error(&schemas, schema, value, true) {
        panic!(
            "{name} rejected {} ({}): {}",
            error.instance_path, error.keyword, error.message
        );
    }
}

pub struct TempDir {
    path: PathBuf,
}

impl TempDir {
    pub fn new(label: &str) -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let id = NEXT.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!(
            "offing-artifacts-{label}-{}-{id}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&path);
        std::fs::create_dir_all(&path).unwrap();
        Self { path }
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn text(&self) -> String {
        self.path.to_string_lossy().into_owned()
    }

    pub fn write(&self, relative: &str, contents: &str) {
        let full = self.path.join(relative);
        if let Some(parent) = full.parent() {
            std::fs::create_dir_all(parent).unwrap();
        }
        std::fs::write(full, contents).unwrap();
    }

    pub fn write_bytes(&self, relative: &str, contents: &[u8]) {
        let full = self.path.join(relative);
        if let Some(parent) = full.parent() {
            std::fs::create_dir_all(parent).unwrap();
        }
        std::fs::write(full, contents).unwrap();
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.path);
    }
}

pub fn repo_fixture(relative: &str) -> String {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(relative)
        .to_string_lossy()
        .into_owned()
}

pub fn fixture_files(directory: &str) -> Vec<String> {
    fn walk(path: &Path, found: &mut Vec<String>) {
        let Ok(entries) = std::fs::read_dir(path) else {
            return;
        };
        let mut paths: Vec<_> = entries.filter_map(Result::ok).collect();
        paths.sort_by_key(|entry| entry.file_name());
        for entry in paths {
            let child = entry.path();
            if child.is_dir() {
                walk(&child, found);
            } else if child.is_file() {
                found.push(child.to_string_lossy().into_owned());
            }
        }
    }
    let mut found = Vec::new();
    walk(Path::new(&repo_fixture(directory)), &mut found);
    found.sort();
    found
}
