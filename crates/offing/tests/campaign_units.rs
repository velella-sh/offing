use std::sync::atomic::{AtomicU64, Ordering};

use offing::port::campaign::host_config::HostTarget;
use offing::port::campaign::proof::{CampaignProof, read_campaign_proof, save_campaign_proof};
use offing::port::campaign::publication::draft;
use offing::port::fleet::remote::parse_url;
use offing::port::proof::document::digest;
use serde_json::{Map, Value, json};

const STATE: &str = include_str!("../../../tests/fixtures/campaign-20/state.json");
const EVIDENCE: &str = include_str!("../../../tests/fixtures/campaign-20/evidence.json");

fn target_for(row: &Value) -> HostTarget {
    let host = row.get("host").and_then(Value::as_str).unwrap();
    let publication = row.get("publication").unwrap();
    HostTarget {
        repo: row.get("name").and_then(Value::as_str).unwrap().to_owned(),
        base_branch: publication
            .get("baseBranch")
            .and_then(Value::as_str)
            .unwrap()
            .to_owned(),
        gitlab: host != "https://github.com",
        origin: parse_url(host).unwrap(),
        token: "fixture-token".to_owned(),
        actor_id: publication.get("actorId").and_then(Value::as_f64).unwrap(),
    }
}

#[test]
fn campaign_20_fixture_preserves_proof_drafts_and_publication_links() {
    let state: Value = serde_json::from_str(STATE).unwrap();
    let evidence: Value = serde_json::from_str(EVIDENCE).unwrap();
    let proofs = evidence.get("proofs").and_then(Value::as_object).unwrap();
    let rows = state.get("repositories").and_then(Value::as_array).unwrap();
    let mut matched = 0usize;
    let mut with_proof = 0usize;
    for row in rows {
        let name = row.get("name").and_then(Value::as_str).unwrap();
        let Some(entry) = proofs.get(name) else {
            continue;
        };
        with_proof += 1;
        let Some(expected) = row.get("publication") else {
            continue;
        };
        matched += 1;
        let bundle = entry.get("bundle").and_then(Value::as_str).unwrap();
        let proof = CampaignProof {
            head: entry
                .get("head")
                .and_then(Value::as_str)
                .unwrap()
                .to_owned(),
            sha256: digest(bundle),
            bundle: bundle.to_owned(),
            checkout: "/fixture/checkout".into(),
        };
        let target = target_for(row);
        let rendered = draft(&state, row, &target, &proof).unwrap();
        assert_eq!(
            rendered.body,
            entry.get("body").and_then(Value::as_str).unwrap(),
            "draft body for {name}"
        );
        let publication = rendered.publication;
        for key in ["branch", "baseBranch", "head", "bodySha256", "proofSha256"] {
            assert_eq!(publication.get(key), expected.get(key), "{key} for {name}");
        }
        assert_eq!(
            publication.get("actorId").and_then(Value::as_f64),
            expected.get("actorId").and_then(Value::as_f64),
            "actorId for {name}"
        );
        assert_eq!(
            digest(&rendered.body),
            expected.get("bodySha256").unwrap().as_str().unwrap()
        );
    }
    assert_eq!(with_proof, proofs.len());
    assert_eq!(with_proof, 18);
    assert_eq!(matched, 14);
    assert_eq!(rows.len(), 20);
}

fn fixture_proof() -> (Value, Value, Value) {
    let state: Value = serde_json::from_str(STATE).unwrap();
    let evidence: Value = serde_json::from_str(EVIDENCE).unwrap();
    let row = state
        .get("repositories")
        .and_then(Value::as_array)
        .unwrap()
        .iter()
        .find(|row| row.get("run").and_then(Value::as_str).is_some())
        .cloned()
        .unwrap();
    let name = row.get("name").and_then(Value::as_str).unwrap();
    let entry = evidence
        .get("proofs")
        .and_then(|proofs| proofs.get(name))
        .cloned()
        .unwrap();
    (row, entry, evidence)
}

static RUN_COUNTER: AtomicU64 = AtomicU64::new(0);

fn unique_run_id() -> String {
    format!(
        "pro{}{}",
        std::process::id() % 100000,
        RUN_COUNTER.fetch_add(1, Ordering::SeqCst)
    )
}

fn proof_files(entry: &Value) -> Vec<(String, String)> {
    let bundle: Map<String, Value> =
        serde_json::from_str(entry.get("bundle").and_then(Value::as_str).unwrap()).unwrap();
    let mut files: Vec<(String, String)> = bundle
        .into_iter()
        .map(|(name, value)| (name, value.as_str().unwrap().to_owned()))
        .collect();
    files.sort_by(|left, right| left.0.encode_utf16().cmp(right.0.encode_utf16()));
    files
}

#[test]
fn campaign_proof_round_trips_fixture_bundle_and_rejects_extra_files() {
    let (mut row, entry, _) = fixture_proof();
    let run_id = unique_run_id();
    row.as_object_mut()
        .unwrap()
        .insert("run".into(), Value::String(run_id.clone()));
    let directory = std::env::temp_dir().join(format!("offing-autopilot-{run_id}"));
    let _ = std::fs::remove_dir_all(&directory);
    std::fs::create_dir_all(&directory).unwrap();
    let files = proof_files(&entry);
    save_campaign_proof(&directory.to_string_lossy(), &row, &files).unwrap();
    let proof = read_campaign_proof(&row, &json!({})).unwrap();
    assert_eq!(
        proof.head,
        entry.get("head").and_then(Value::as_str).unwrap()
    );
    assert_eq!(
        proof.bundle,
        entry.get("bundle").and_then(Value::as_str).unwrap()
    );
    assert_eq!(proof.sha256, digest(&proof.bundle));
    assert_eq!(proof.checkout, directory.join("checkout").to_string_lossy());
    assert_eq!(
        proof.sha256,
        row.get("publication")
            .and_then(|publication| publication.get("proofSha256"))
            .and_then(Value::as_str)
            .unwrap()
    );

    let mut extra = files.clone();
    extra.push(("offing-extra.txt".into(), "not in manifest".into()));
    let other_run = unique_run_id();
    row.as_object_mut()
        .unwrap()
        .insert("run".into(), Value::String(other_run.clone()));
    let other_directory = std::env::temp_dir().join(format!("offing-autopilot-{other_run}"));
    let _ = std::fs::remove_dir_all(&other_directory);
    std::fs::create_dir_all(&other_directory).unwrap();
    save_campaign_proof(&other_directory.to_string_lossy(), &row, &extra).unwrap();
    let error = read_campaign_proof(&row, &json!({})).unwrap_err();
    assert_eq!(
        error.message,
        "Campaign proof contains files outside its evidence manifest."
    );
    let _ = std::fs::remove_dir_all(&directory);
    let _ = std::fs::remove_dir_all(&other_directory);
}
