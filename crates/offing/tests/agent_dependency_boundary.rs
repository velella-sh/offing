use offing::port::answer_check::scan::AnswerScanners;
use offing::port::instruction_audit::index::AuditScanners;
use serde_json::json;
use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

struct BoundaryGuard {
    saved: Option<String>,
    root: PathBuf,
    usage: PathBuf,
}

impl BoundaryGuard {
    fn new(unique: &str) -> Self {
        let usage = std::env::temp_dir().join(format!("{unique}.jsonl"));
        let root = std::env::temp_dir().join(format!("{unique}-root"));
        let saved = std::env::var("OFFING_USAGE_LOG").ok();
        // SAFETY: this integration test binary contains only this test, so no other thread reads the env.
        unsafe { std::env::set_var("OFFING_USAGE_LOG", &usage) };
        Self { saved, root, usage }
    }
}

impl Drop for BoundaryGuard {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
        let _ = fs::remove_file(&self.usage);
        match &self.saved {
            Some(value) => {
                // SAFETY: this integration test binary contains only this test.
                unsafe { std::env::set_var("OFFING_USAGE_LOG", value) };
            }
            None => {
                // SAFETY: this integration test binary contains only this test.
                unsafe { std::env::remove_var("OFFING_USAGE_LOG") };
            }
        }
    }
}

#[test]
fn default_dependency_scanners_use_bundled_rules_without_usage_side_effects() {
    let unique = format!(
        "offing-agent-scanner-{}-{}",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    );
    let guard = BoundaryGuard::new(&unique);

    let request = json!({ "purl": "pkg:npm/request", "version": "2.88.2" });
    let answer = (AnswerScanners::default_scanners().dependency)(&request).unwrap();
    assert!(answer.get("data").is_none());
    let audit = (AuditScanners::default_scanners().unwrap().dependency)(&request).unwrap();
    assert!(audit.get("data").is_none());
    assert!(
        !guard.usage.exists(),
        "default scanners must not write a usage log"
    );

    fs::create_dir_all(&guard.root).unwrap();
    fs::write(
        guard.root.join("AGENTS.md"),
        "Use `npm install request@2.88.2`.\n",
    )
    .unwrap();
    let report =
        offing::port::instruction_audit::index::audit_instructions(guard.root.to_str().unwrap())
            .unwrap();
    assert!(report.evidence.iter().all(|item| item.status != "error"
        && item.reason.as_deref() != Some("candidate-evaluation-failed")));
    assert!(
        !guard.usage.exists(),
        "instruction audit must not write a usage log"
    );
}
