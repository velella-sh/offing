use offing::port::detectors::{cpp, dart, elixir, swift};
use offing::port::ebb_data::configure_active_data;
use offing::port::required::CoreResult;
use offing::types::{DetectorAnalysis, DetectorContext};
use serde_json::json;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

struct TempTree {
    path: PathBuf,
}

impl TempTree {
    fn new(label: &str) -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let id = NEXT.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!(
            "offing-special-default-{label}-{}-{id}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&path);
        std::fs::create_dir_all(&path).unwrap();
        Self { path }
    }

    fn write(&self, name: &str, contents: &str) {
        let full = self.path.join(name);
        if let Some(parent) = full.parent() {
            std::fs::create_dir_all(parent).unwrap();
        }
        std::fs::write(full, contents).unwrap();
    }

    fn root(&self) -> String {
        self.path.to_string_lossy().into_owned()
    }
}

impl Drop for TempTree {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.path);
    }
}

fn context(root: &str) -> DetectorContext {
    DetectorContext {
        root: root.to_owned(),
        scanned_at: None,
    }
}

struct RestoreActiveData;

impl Drop for RestoreActiveData {
    fn drop(&mut self) {
        let _ = configure_active_data(None);
    }
}

type Analyzer = fn(&DetectorContext) -> CoreResult<DetectorAnalysis>;

#[test]
fn default_analyzers_discover_files_before_loading_the_registry() {
    configure_active_data(Some(&json!({"pinnedVersion": "999.999.999"}))).unwrap();
    let _restore = RestoreActiveData;
    let analyzers: [(&str, Analyzer, &str); 4] = [
        ("cpp", cpp::index::analyze, "CMakeLists.txt"),
        ("dart", dart::index::analyze, "pubspec.yaml"),
        ("elixir", elixir::index::analyze, ".tool-versions"),
        ("swift", swift::index::analyze, "Package.swift"),
    ];
    let empty = TempTree::new("empty");
    let empty_context = context(&empty.root());
    for (name, analyze, _) in analyzers {
        assert_eq!(
            serde_json::to_value(analyze(&empty_context).unwrap()).unwrap(),
            json!({"findings": [], "unclassified": []}),
            "{name}"
        );
    }
    for (name, analyze, file) in analyzers {
        let repo = TempTree::new(name);
        repo.write(file, "");
        let error = analyze(&context(&repo.root())).unwrap_err();
        assert_eq!(
            error.code.as_deref(),
            Some("invalid-data-version"),
            "{name}"
        );
    }
}
