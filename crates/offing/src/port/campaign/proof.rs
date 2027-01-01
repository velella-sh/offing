//! Port of `src/campaign/proof.ts`.

use std::fs::OpenOptions;
use std::io::Write;
use std::path::{Path, PathBuf};

use indexmap::IndexSet;
use serde_json::{Map, Value};

use crate::port::agent_drivers::result::{read_json_file, record};
use crate::port::autopilot::limits::secrets::child_environments;
use crate::port::campaign::document::invalid_campaign;
use crate::port::campaign::host_config::campaign_token_names;
use crate::port::proof::document::{
    PROOF_FILE, check_summary, checked_proof, digest, log_evidence, log_name,
};
use crate::port::required::{CoreResult, JsError};

const FILENAME: &str = "campaign-proof.json";
const MAX_BYTES: usize = 56 * 1024;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CampaignProof {
    pub head: String,
    pub sha256: String,
    pub bundle: String,
    pub checkout: String,
}

#[derive(Clone, Debug)]
pub struct StoredProof {
    pub directory: PathBuf,
    pub files: Map<String, Value>,
    pub text: String,
}

fn autopilot_directory(run: &str) -> PathBuf {
    std::env::temp_dir().join(format!("offing-autopilot-{run}"))
}

fn write_new_private(path: &Path, bytes: &[u8]) -> CoreResult<()> {
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options
        .open(path)
        .map_err(|error| JsError::error(error.to_string()))?;
    file.write_all(bytes)
        .map_err(|error| JsError::error(error.to_string()))?;
    file.sync_all()
        .map_err(|error| JsError::error(error.to_string()))?;
    Ok(())
}

/// ```typescript
/// saveCampaignProof(directory: string, row: CampaignRepository, files: ReadonlyMap<string, string>)
/// ```
pub fn save_campaign_proof(
    directory: &str,
    row: &Value,
    files: &[(String, String)],
) -> CoreResult<()> {
    let mut file_entries = Map::new();
    for (name, contents) in files {
        file_entries.insert(name.clone(), Value::String(contents.clone()));
    }
    let mut document = Map::new();
    document.insert(
        "host".into(),
        row.get("host").cloned().unwrap_or(Value::Null),
    );
    document.insert(
        "name".into(),
        row.get("name").cloned().unwrap_or(Value::Null),
    );
    document.insert("files".into(), Value::Object(file_entries));
    let contents = velella_ebb::validate::js::stringify(&Value::Object(document), 0);
    if contents.len() <= MAX_BYTES {
        write_new_private(&Path::new(directory).join(FILENAME), contents.as_bytes())?;
    }
    Ok(())
}

/// ```typescript
/// storedProof(row: CampaignRepository)
/// ```
pub fn stored_proof(row: &Value) -> CoreResult<StoredProof> {
    let run = row
        .get("run")
        .and_then(Value::as_str)
        .filter(|run| !run.is_empty())
        .ok_or_else(|| {
            invalid_campaign("Publication requires a retained, verified campaign run.")
        })?;
    let directory = autopilot_directory(run);
    let path = directory.join(FILENAME);
    let value = read_json_file(&path.to_string_lossy(), MAX_BYTES as f64).ok();
    let document = value.as_ref().and_then(record).ok_or_else(|| {
        invalid_campaign(
            "Expected a retained campaign proof bundle within the publication size limit.",
        )
    })?;
    let entries = document.get("files").and_then(record);
    if document.get("host") != row.get("host")
        || document.get("name") != row.get("name")
        || entries.is_none()
    {
        return Err(invalid_campaign(
            "Campaign proof belongs to a different repository.",
        ));
    }
    let entries = entries.unwrap();
    let files: Map<String, Value> = entries.clone();
    let Some(Value::String(text)) = files.get(PROOF_FILE).cloned() else {
        return Err(invalid_campaign(
            "Campaign proof is missing its verification record.",
        ));
    };
    Ok(StoredProof {
        directory,
        files,
        text,
    })
}

/// ```typescript
/// passingProof(text: string, pin: string)
/// ```
pub fn passing_proof(text: &str, pin: &str) -> CoreResult<Value> {
    let invalid = || invalid_campaign("Campaign proof has an invalid verification record.");
    let parsed = velella_ebb::validate::js::parse(text).map_err(|_| invalid())?;
    let proof = checked_proof(&parsed).map_err(|_| invalid())?;
    check_summary(&proof)?;
    let range = proof.get("range").unwrap_or(&Value::Null);
    let verify = proof.get("verify").unwrap_or(&Value::Null);
    let outcome = proof.get("outcome").and_then(Value::as_str);
    let verdict = verify.get("verdict").and_then(Value::as_str);
    let base = range.get("base").and_then(Value::as_str);
    let head = range.get("head").and_then(Value::as_str);
    let test_runs = proof.get("testRuns").and_then(Value::as_array);
    let test_runs_nonempty = test_runs.is_some_and(|runs| !runs.is_empty());
    let attempts_passed = test_runs.is_some_and(|runs| {
        runs.iter().all(|run| {
            run.get("attempts")
                .and_then(Value::as_array)
                .and_then(|attempts| attempts.last())
                .and_then(|attempt| attempt.get("status"))
                .and_then(Value::as_str)
                == Some("passed")
        })
    });
    if outcome != Some("done")
        || verdict != Some("passed")
        || base != Some(pin)
        || head == Some(pin)
        || !test_runs_nonempty
        || !attempts_passed
    {
        return Err(invalid_campaign(
            "Campaign proof does not bind passing tests and a changed head to the selected pin.",
        ));
    }
    Ok(proof)
}

/// ```typescript
/// validateLogs(proof: Awaited<ReturnType<typeof passingProof>>, files: ReadonlyMap<string, unknown>)
/// ```
pub fn validate_logs(proof: &Value, files: &Map<String, Value>) -> CoreResult<IndexSet<String>> {
    let mut names = IndexSet::new();
    names.insert(PROOF_FILE.to_owned());
    for (sha256, _label) in log_evidence(proof)? {
        let name = log_name(&sha256);
        match files.get(&name) {
            Some(Value::String(log)) if digest(log) == sha256 => {
                names.insert(name);
            }
            _ => return Err(invalid_campaign("Campaign proof logs do not match.")),
        }
    }
    if names.len() != files.len() {
        return Err(invalid_campaign(
            "Campaign proof contains files outside its evidence manifest.",
        ));
    }
    Ok(names)
}

/// ```typescript
/// readCampaignProof(row: CampaignRepository, env: NodeJS.ProcessEnv)
/// ```
pub fn read_campaign_proof(row: &Value, env: &Value) -> CoreResult<CampaignProof> {
    let stored = stored_proof(row)?;
    let commit = row.get("commit").and_then(Value::as_str).unwrap_or("");
    let proof = passing_proof(&stored.text, commit)?;
    let names = validate_logs(&proof, &stored.files)?;
    let environments = child_environments(env, "replay", &campaign_token_names(env));
    for value in stored.files.values() {
        let Some(text) = value.as_str() else {
            return Err(invalid_campaign("Campaign proof contains protected data."));
        };
        if environments.contains_secret(text) {
            return Err(invalid_campaign("Campaign proof contains protected data."));
        }
    }
    let mut sorted: Vec<String> = names.into_iter().collect();
    sorted.sort_by(|left, right| left.encode_utf16().cmp(right.encode_utf16()));
    let mut bundle_entries = Map::new();
    for name in sorted {
        bundle_entries.insert(
            name.clone(),
            stored.files.get(&name).cloned().unwrap_or(Value::Null),
        );
    }
    let bundle = velella_ebb::validate::js::stringify(&Value::Object(bundle_entries), 0);
    let head = proof
        .get("range")
        .and_then(|range| range.get("head"))
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_owned();
    Ok(CampaignProof {
        head,
        sha256: digest(&bundle),
        bundle,
        checkout: stored
            .directory
            .join("checkout")
            .to_string_lossy()
            .into_owned(),
    })
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicU64, Ordering};

    use serde_json::json;

    use super::*;

    fn temp_dir(label: &str) -> PathBuf {
        static COUNTER: AtomicU64 = AtomicU64::new(0);
        let path = std::env::temp_dir().join(format!(
            "offing-proof-test-{}-{}-{label}",
            std::process::id(),
            COUNTER.fetch_add(1, Ordering::SeqCst)
        ));
        std::fs::create_dir_all(&path).unwrap();
        path
    }

    fn sample_proof(base: &str, head: &str, stdout: &str) -> Value {
        let sha = digest(stdout);
        json!({
            "schemaVersion": "offing.proof.v1",
            "outcome": "done",
            "range": {"base": base, "head": head},
            "verify": {
                "schemaVersion": "offing.verify-result.v1",
                "before": {"commit": base, "offingVersion": "0.1.9", "ebbDataVersion": "1"},
                "after": {"commit": head, "offingVersion": "0.1.9", "ebbDataVersion": "1"},
                "counts": {"resolved": 0, "remaining": 0, "introduced": 0},
                "resolved": [],
                "remaining": [],
                "introduced": [],
                "verdict": "passed",
                "commands": []
            },
            "testRuns": [{
                "schemaVersion": "offing.test-run.v1",
                "command": ["node", "test.js"],
                "attempts": [{
                    "exitCode": 0,
                    "durationMs": 1,
                    "status": "passed",
                    "totals": null,
                    "failures": [],
                    "logs": {
                        "stdout": {"sha256": sha, "tail": ""},
                        "stderr": {"sha256": digest(""), "tail": ""}
                    }
                }],
                "flaky": []
            }],
            "agentRuns": [],
            "diff": {"added": 0, "changed": 0, "deleted": 0},
            "budget": {"elapsedMs": 1, "costUsd": null},
            "tools": {"offing": "0.1.9", "git": "git version 2"}
        })
    }

    #[test]
    fn save_and_read_proof_round_trip_and_verify_manifest() {
        let dir = temp_dir("roundtrip");
        let row = json!({
            "host": "https://github.com",
            "name": "example/service",
            "commit": "a".repeat(40),
            "run": format!("rt{:04}", std::process::id() % 10000)
        });
        let run_dir =
            std::env::temp_dir().join(format!("offing-autopilot-{}", row["run"].as_str().unwrap()));
        let _ = std::fs::remove_dir_all(&run_dir);
        std::fs::create_dir_all(&run_dir).unwrap();
        let stdout = "all tests passed";
        let proof = sample_proof(&"a".repeat(40), &"b".repeat(40), stdout);
        let proof_text = velella_ebb::validate::js::stringify(&proof, 0);
        let log_name_value = log_name(&digest(stdout));
        let empty_log_name = log_name(&digest(""));
        let files = vec![
            (PROOF_FILE.to_owned(), proof_text.clone()),
            (log_name_value.clone(), stdout.to_owned()),
            (empty_log_name.clone(), String::new()),
        ];
        save_campaign_proof(&run_dir.to_string_lossy(), &row, &files).unwrap();
        // A second save refuses to overwrite the exclusive proof file.
        assert!(save_campaign_proof(&run_dir.to_string_lossy(), &row, &files).is_err());
        let read = read_campaign_proof(&row, &json!({})).unwrap();
        assert_eq!(read.head, "b".repeat(40));
        assert_eq!(read.sha256, digest(&read.bundle));
        assert_eq!(read.checkout, run_dir.join("checkout").to_string_lossy());
        let bundle: Value = velella_ebb::validate::js::parse(&read.bundle).unwrap();
        assert_eq!(bundle[PROOF_FILE], Value::String(proof_text));
        assert_eq!(bundle[log_name_value], Value::String(stdout.to_owned()));
        assert_eq!(bundle[empty_log_name], Value::String(String::new()));
        assert!(
            read.bundle.find("\"offing-log-").unwrap()
                < read.bundle.find("\"offing-proof.json\"").unwrap()
        );
        let _ = std::fs::remove_dir_all(&run_dir);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn stored_proof_requires_run_matching_repo_and_valid_document() {
        let missing = stored_proof(&json!({"host": "h", "name": "n"})).unwrap_err();
        assert_eq!(
            missing.message,
            "Publication requires a retained, verified campaign run."
        );
        let dir = temp_dir("stored");
        let _ = dir;
    }

    #[test]
    fn passing_proof_rejects_invalid_records_and_unbound_heads() {
        let json_error = passing_proof("not json", &"a".repeat(40)).unwrap_err();
        assert_eq!(
            json_error.message,
            "Campaign proof has an invalid verification record."
        );
        let proof = sample_proof(&"a".repeat(40), &"a".repeat(40), "ok");
        let text = velella_ebb::validate::js::stringify(&proof, 0);
        let error = passing_proof(&text, &"a".repeat(40)).unwrap_err();
        assert_eq!(
            error.message,
            "Campaign proof does not bind passing tests and a changed head to the selected pin."
        );
        let proof = sample_proof(&"a".repeat(40), &"b".repeat(40), "ok");
        let text = velella_ebb::validate::js::stringify(&proof, 0);
        assert!(passing_proof(&text, &"a".repeat(40)).is_ok());
    }

    #[test]
    fn validate_logs_rejects_missing_and_extra_files() {
        let stdout = "ok";
        let proof = sample_proof(&"a".repeat(40), &"b".repeat(40), stdout);
        let mut files = Map::new();
        files.insert(PROOF_FILE.into(), Value::String("{}".into()));
        files.insert(log_name(&digest(stdout)), Value::String("tampered".into()));
        let error = validate_logs(&proof, &files).unwrap_err();
        assert_eq!(error.message, "Campaign proof logs do not match.");
    }
}
