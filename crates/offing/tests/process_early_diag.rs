use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use serde_json::{Value, json};

fn temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "offing-early-fixture-{}-{name}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn fixture_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/early-exit-stdio")
}

fn markers(dir: &Path) -> Value {
    let mut names: Vec<String> = fs::read_dir(dir)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    json!(names)
}

#[test]
fn process_early_exit_diag() {
    let fixture = fixture_dir();
    let parent = fixture.join("parent.cjs");
    let mut results = Vec::new();
    for mode in ["inherit", "detached", "natural", "detached-natural"] {
        let rust_dir = temp_dir(&format!("rust-{mode}"));
        let started = Instant::now();
        let rust_output = offing::port::agent_drivers::process::run_process(
            "node",
            &[parent.to_string_lossy().into_owned()],
            &json!({
                "cwd": rust_dir.to_string_lossy(),
                "timeoutMs": 500,
                "env": {
                    "FIXTURE_DIR": fixture.to_string_lossy(),
                    "STATE_DIR": rust_dir.to_string_lossy(),
                    "STDIO_MODE": mode
                }
            }),
            false,
        )
        .unwrap();
        let rust_elapsed = started.elapsed().as_millis();
        std::thread::sleep(Duration::from_millis(300));
        let rust_markers = markers(&rust_dir);

        let ts_dir = temp_dir(&format!("ts-{mode}"));
        let runner = fixture.join("baseline-runner.mjs");
        let ts = std::process::Command::new("node")
            .args([
                "--experimental-strip-types",
                runner.to_string_lossy().as_ref(),
            ])
            .current_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."))
            .env("FIXTURE_DIR", &fixture)
            .env("STATE_DIR", &ts_dir)
            .env("TIMEOUT_MS", "500")
            .env("STDIO_MODE", mode)
            .output()
            .unwrap();
        assert!(
            ts.status.success(),
            "baseline failed: {}",
            String::from_utf8_lossy(&ts.stderr)
        );
        let ts_value: Value = serde_json::from_slice(&ts.stdout).unwrap();
        std::thread::sleep(Duration::from_millis(300));
        let ts_markers = markers(&ts_dir);
        results.push(json!({
            "mode": mode,
            "rust": {"elapsedMs": rust_elapsed, "output": rust_output, "markers": rust_markers},
            "typescript": {"result": ts_value, "markers": ts_markers}
        }));
    }
    panic!("{}", serde_json::to_string(&results).unwrap());
}
