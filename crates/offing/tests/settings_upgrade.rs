use offing::port::offing_error::PortResult;
use offing::port::upgrade::publish::{
    ApiTarget, RemoteBranch, UpgradeBoundary, UpsertOutcome, commit_and_push, publish_upgrade,
    render_body, write_changes,
};
use serde_json::{Value, json};
use std::collections::VecDeque;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT_ID: AtomicU64 = AtomicU64::new(0);

struct TempDir {
    path: PathBuf,
}

impl TempDir {
    fn new(prefix: &str) -> Self {
        let id = NEXT_ID.fetch_add(1, Ordering::SeqCst);
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir().join(format!(
            "offing-upgrade-{prefix}-{}-{id}-{nanos}",
            std::process::id()
        ));
        fs::create_dir_all(&path).unwrap();
        Self { path }
    }

    fn path(&self) -> &Path {
        &self.path
    }

    fn string(&self) -> String {
        self.path.to_string_lossy().into_owned()
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

struct FakeBoundary {
    calls: Vec<String>,
    github_queue: VecDeque<PortResult<Value>>,
    git_queue: VecDeque<PortResult<String>>,
    find_response: Option<PortResult<Option<Value>>>,
    remote_response: Option<PortResult<RemoteBranch>>,
    limit_response: Option<PortResult<Option<String>>>,
    upsert_response: Option<PortResult<UpsertOutcome>>,
    pushed: Vec<String>,
    upsert_body: Option<String>,
    upsert_title: Option<String>,
    limit_existing: Option<Option<Value>>,
    inspect_title: Option<String>,
    apis: Vec<ApiTarget>,
}

impl FakeBoundary {
    fn new() -> Self {
        Self {
            calls: Vec::new(),
            github_queue: VecDeque::new(),
            git_queue: VecDeque::new(),
            find_response: None,
            remote_response: None,
            limit_response: None,
            upsert_response: None,
            pushed: Vec::new(),
            upsert_body: None,
            upsert_title: None,
            limit_existing: None,
            inspect_title: None,
            apis: Vec::new(),
        }
    }

    fn git(&mut self, root: &str, args: &[String]) -> PortResult<String> {
        self.calls
            .push(format!("git {} [{}]", args.join(" "), root.len()));
        if let Some(response) = self.git_queue.pop_front() {
            response
        } else {
            Ok(String::new())
        }
    }
}

impl UpgradeBoundary for FakeBoundary {
    fn github_request(
        &mut self,
        api: &ApiTarget,
        method: &str,
        path: &str,
        body: Option<&Value>,
    ) -> PortResult<Value> {
        self.calls.push(format!("github {method} {path} {body:?}"));
        self.apis.push(api.clone());
        self.github_queue
            .pop_front()
            .unwrap_or(Ok(json!({ "default_branch": "main" })))
    }

    fn find_pull_request(&mut self, api: &ApiTarget, branch: &str) -> PortResult<Option<Value>> {
        self.calls.push(format!("find {} {branch}", api.repository));
        self.find_response.take().unwrap_or(Ok(None))
    }

    fn inspect_remote_branch(
        &mut self,
        root: &str,
        branch: &str,
        title: &str,
    ) -> PortResult<RemoteBranch> {
        self.calls.push(format!("inspect {root} {branch}"));
        self.inspect_title = Some(title.to_string());
        self.remote_response.take().unwrap_or(Ok(RemoteBranch {
            sha: String::new(),
            bot_owned: true,
        }))
    }

    fn limit_refusal(
        &mut self,
        api: &ApiTarget,
        root: &str,
        existing: Option<&Value>,
    ) -> PortResult<Option<String>> {
        self.calls
            .push(format!("limit {} {}", api.repository, root.len()));
        self.limit_existing = Some(existing.cloned());
        self.limit_response.take().unwrap_or(Ok(None))
    }

    fn push_branch(&mut self, root: &str, branch: &str, _remote: &RemoteBranch) -> PortResult<()> {
        self.calls.push(format!("push {root} {branch}"));
        self.pushed.push(branch.to_string());
        Ok(())
    }

    fn upsert_fix_pull_request(
        &mut self,
        api: &ApiTarget,
        base_branch: &str,
        branch: &str,
        body: &str,
        _existing: Option<&Value>,
        title: &str,
    ) -> PortResult<UpsertOutcome> {
        self.calls
            .push(format!("upsert {} {base_branch} {branch}", api.repository));
        self.upsert_body = Some(body.to_string());
        self.upsert_title = Some(title.to_string());
        self.upsert_response.take().unwrap_or(Ok(UpsertOutcome {
            status: "opened".into(),
            number: Some(3.0),
            url: Some("https://github.test/o/r/pull/3".into()),
        }))
    }

    fn git(&mut self, root: &str, args: &[String]) -> PortResult<String> {
        FakeBoundary::git(self, root, args)
    }
}

const BOUNDARY: &str = include_str!("../../../rust/module-cases/settings-boundary.json");

fn boundary_value(id: &str) -> Value {
    let corpus: Value = serde_json::from_str(BOUNDARY).unwrap();
    corpus["cases"]
        .as_array()
        .unwrap()
        .iter()
        .find(|case| case["id"].as_str() == Some(id))
        .and_then(|case| case.get("expected"))
        .and_then(|expected| expected.get("value"))
        .cloned()
        .unwrap_or_else(|| panic!("missing boundary recording {id}"))
}

fn upsert_outcome(id: &str) -> UpsertOutcome {
    let outcome = boundary_value(id)["outcome"].clone();
    UpsertOutcome {
        status: outcome["status"].as_str().unwrap().to_string(),
        number: outcome["number"].as_f64(),
        url: outcome["url"].as_str().map(str::to_string),
    }
}

fn base_setup(boundary: &mut FakeBoundary, head: &str) {
    boundary
        .github_queue
        .push_back(Ok(boundary_value("boundary-github-repo")["result"].clone()));
    boundary.git_queue.push_back(Ok(String::new()));
    boundary
        .git_queue
        .push_back(Ok(format!("{head}\trefs/heads/main\n")));
    boundary.git_queue.push_back(Ok(format!("{head}\n")));
}

fn plan() -> Value {
    json!({
        "name": "Node Pkg",
        "version": "24.0.0-rc.1",
        "changes": [{ "path": "Dockerfile", "before": "old", "after": "new" }],
        "refusals": ["src/x.js:1 not changed"],
        "warnings": ["target end-of-life"],
        "note": "uses `beta`\nnote"
    })
}

#[test]
fn publish_upgrade_opens_a_pull_request_and_restores_the_checkout() {
    let root = TempDir::new("publish-open");
    fs::write(root.path().join("Dockerfile"), "old").unwrap();
    let mut boundary = FakeBoundary::new();
    base_setup(&mut boundary, "abc123");
    let empty_find = boundary_value("boundary-find-empty");
    assert!(empty_find["pull"].is_null());
    boundary.find_response = Some(Ok(None));
    boundary.upsert_response = Some(Ok(upsert_outcome("boundary-upsert-opened")));
    boundary.git_queue.push_back(Ok("main\n".into()));
    boundary.git_queue.push_back(Ok(String::new())); // checkout --detach
    boundary.git_queue.push_back(Ok(String::new())); // add
    boundary.git_queue.push_back(Ok(String::new())); // commit
    boundary.git_queue.push_back(Ok(String::new())); // reset
    boundary.git_queue.push_back(Ok("main\n".into())); // checkout original
    let target = json!({
        "root": root.string(),
        "repository": "o/r",
        "token": "t",
        "identity": { "name": "Bot", "email": "bot@example.invalid" }
    });
    let result = publish_upgrade(&plan(), &target, &mut boundary).unwrap();
    assert_eq!(
        result,
        json!({
            "status": "opened",
            "branch": "offing/upgrade/Node-Pkg-24.0.0-rc.1",
            "number": 3,
            "url": "https://github.test/o/r/pull/3"
        })
    );
    assert_eq!(
        fs::read_to_string(root.path().join("Dockerfile")).unwrap(),
        "new"
    );
    assert_eq!(
        boundary.calls,
        vec![
            "github GET /repos/o/r None".to_string(),
            "git status --porcelain --untracked-files=all [{}]".replace("{}", &root.string().len().to_string()),
            "git ls-remote --refs origin refs/heads/main [{}]".replace("{}", &root.string().len().to_string()),
            "git rev-parse HEAD [{}]".replace("{}", &root.string().len().to_string()),
            format!("inspect {} offing/upgrade/Node-Pkg-24.0.0-rc.1", root.string()),
            "find o/r offing/upgrade/Node-Pkg-24.0.0-rc.1".into(),
            format!("limit o/r {}", root.string().len()),
            "git rev-parse --abbrev-ref HEAD [{}]".replace("{}", &root.string().len().to_string()),
            "git checkout -q --detach [{}]".replace("{}", &root.string().len().to_string()),
            "git add -- Dockerfile [{}]".replace("{}", &root.string().len().to_string()),
            "git -c user.name=Bot -c user.email=bot@example.invalid -c commit.gpgsign=false commit -q -m chore: upgrade Node Pkg to 24.0.0-rc.1 [{}]".replace("{}", &root.string().len().to_string()),
            format!("push {} offing/upgrade/Node-Pkg-24.0.0-rc.1", root.string()),
            "git reset -q --hard [{}]".replace("{}", &root.string().len().to_string()),
            format!("git checkout -q main [{}]", root.string().len()),
            "upsert o/r main offing/upgrade/Node-Pkg-24.0.0-rc.1".into(),
        ]
    );
    assert_eq!(
        boundary.inspect_title.as_deref(),
        Some("chore: upgrade Node Pkg to 24.0.0-rc.1")
    );
    assert_eq!(
        boundary.upsert_title.as_deref(),
        Some("chore: upgrade Node Pkg to 24.0.0-rc.1")
    );
    let expected_body = "Upgrades `Node Pkg` to `24.0.0-rc.1`, as requested with `offing upgrade`.\n\n`uses  beta note`\n\n## Warning: this target has a lifecycle problem\n\n- `target end-of-life`\n\n## Changed files\n\n- `Dockerfile`\n\n## Left for you\n\n- `src/x.js:1 not changed`\n\nOffing did not run your tests; review the diff and the checks before merging.";
    assert_eq!(boundary.upsert_body.as_deref(), Some(expected_body));
    assert_eq!(
        boundary.upsert_body.as_deref(),
        Some(render_body(&plan()).as_str())
    );
    assert_eq!(boundary.apis[0].api_url, "https://api.github.com");
    assert_eq!(boundary.apis[0].repository, "o/r");
    assert_eq!(boundary.apis[0].token, "t");
    assert_eq!(boundary.limit_existing, Some(None));
}

#[test]
fn publish_upgrade_handles_existing_requests_limits_and_protected_branches() {
    let root = TempDir::new("publish-existing");
    fs::write(root.path().join("Dockerfile"), "old").unwrap();
    let target = json!({ "root": root.string(), "repository": "o/r", "token": "t" });

    // An open pull request skips the limit check and updates the request.
    let existing = boundary_value("boundary-find-open")["pull"].clone();
    let mut boundary = FakeBoundary::new();
    base_setup(&mut boundary, "abc");
    boundary.find_response = Some(Ok(Some(existing.clone())));
    boundary.upsert_response = Some(Ok(upsert_outcome("boundary-upsert-updated")));
    boundary.git_queue.push_back(Ok("main\n".into()));
    boundary.git_queue.push_back(Ok(String::new()));
    boundary.git_queue.push_back(Ok(String::new()));
    boundary.git_queue.push_back(Ok(String::new()));
    boundary.git_queue.push_back(Ok(String::new()));
    boundary.git_queue.push_back(Ok("main\n".into()));
    let result = publish_upgrade(&plan(), &target, &mut boundary).unwrap();
    assert_eq!(result["status"], "updated");
    assert_eq!(result["number"], 5);
    assert_eq!(result["url"], "u");
    assert_eq!(boundary.limit_existing, Some(Some(existing)));

    // A merged pull request cannot be reopened, so the limit check treats it as absent.
    let merged = json!({ "state": "closed", "number": 6, "html_url": "u", "merged_at": "2026-01-01T00:00:00Z" });
    let mut boundary = FakeBoundary::new();
    base_setup(&mut boundary, "abc");
    boundary.find_response = Some(Ok(Some(merged)));
    let mut opened = upsert_outcome("boundary-upsert-opened");
    opened.number = Some(7.0);
    opened.url = None;
    boundary.upsert_response = Some(Ok(opened));
    boundary.git_queue.push_back(Ok("main\n".into()));
    boundary.git_queue.push_back(Ok(String::new()));
    boundary.git_queue.push_back(Ok(String::new()));
    boundary.git_queue.push_back(Ok(String::new()));
    boundary.git_queue.push_back(Ok(String::new()));
    boundary.git_queue.push_back(Ok("main\n".into()));
    let result = publish_upgrade(&plan(), &target, &mut boundary).unwrap();
    assert_eq!(
        result,
        json!({ "status": "opened", "branch": "offing/upgrade/Node-Pkg-24.0.0-rc.1", "number": 7 })
    );
    assert_eq!(boundary.limit_existing, Some(None));

    // A branch with foreign commits is protected before any pull request call.
    let mut boundary = FakeBoundary::new();
    base_setup(&mut boundary, "abc");
    boundary.remote_response = Some(Ok(RemoteBranch {
        sha: "def".into(),
        bot_owned: false,
    }));
    let result = publish_upgrade(&plan(), &target, &mut boundary).unwrap();
    assert_eq!(
        result,
        json!({ "status": "protected", "branch": "offing/upgrade/Node-Pkg-24.0.0-rc.1" })
    );
    assert!(!boundary.calls.iter().any(|call| call.starts_with("find ")));
    assert!(!boundary.calls.iter().any(|call| call.starts_with("push ")));

    // A pull-request limit defers the run before committing.
    let reason = boundary_value("boundary-limit-cap")["reason"]
        .as_str()
        .unwrap()
        .to_string();
    let mut boundary = FakeBoundary::new();
    base_setup(&mut boundary, "abc");
    boundary.limit_response = Some(Ok(Some(reason.clone())));
    let result = publish_upgrade(&plan(), &target, &mut boundary).unwrap();
    assert_eq!(
        result,
        json!({
            "status": "deferred",
            "branch": "offing/upgrade/Node-Pkg-24.0.0-rc.1",
            "reason": reason
        })
    );
    assert!(!boundary.calls.iter().any(|call| call.contains("checkout")));
    assert!(
        !boundary
            .calls
            .iter()
            .any(|call| call.starts_with("upsert "))
    );
}

#[test]
fn publish_upgrade_slugifies_names_and_strips_lock_suffixes() {
    let root = TempDir::new("publish-slug");
    let target = json!({ "root": root.string(), "repository": "o/r", "token": "t", "apiUrl": "https://api.enterprise/api/v3" });
    for (name, version, expected) in [
        ("my pkg", "1.0..0.lock", "offing/upgrade/my-pkg-1.0.0"),
        ("a", "1.", "offing/upgrade/a-1"),
        ("B@C", "2", "offing/upgrade/B-C-2"),
    ] {
        let mut boundary = FakeBoundary::new();
        base_setup(&mut boundary, "abc");
        boundary.remote_response = Some(Ok(RemoteBranch {
            sha: "s".into(),
            bot_owned: false,
        }));
        let plan_value = json!({ "name": name, "version": version, "changes": [], "refusals": [], "warnings": [] });
        let result = publish_upgrade(&plan_value, &target, &mut boundary).unwrap();
        assert_eq!(result["branch"], expected, "{name} {version}");
        assert_eq!(boundary.apis[0].api_url, "https://api.enterprise/api/v3");
    }
}

#[test]
fn publishable_base_refuses_missing_branch_dirty_tree_and_stale_checkout() {
    let root = TempDir::new("publish-base");
    let target = json!({ "root": root.string(), "repository": "o/r", "token": "t" });
    let plan_value =
        json!({ "name": "x", "version": "1", "changes": [], "refusals": [], "warnings": [] });

    let mut boundary = FakeBoundary::new();
    boundary.github_queue.push_back(Ok(json!({})));
    let error = publish_upgrade(&plan_value, &target, &mut boundary).unwrap_err();
    assert_eq!(
        boundary_value("boundary-github-default-url")["result"]["default_branch"],
        "main"
    );
    assert_eq!(error.name, "Error");
    assert_eq!(error.message, "GitHub named no default branch for o/r.");
    assert_eq!(boundary.calls.len(), 1);

    let mut boundary = FakeBoundary::new();
    boundary
        .github_queue
        .push_back(Ok(json!({ "default_branch": "main" })));
    boundary.git_queue.push_back(Ok(" M file\n".into()));
    let error = publish_upgrade(&plan_value, &target, &mut boundary).unwrap_err();
    assert_eq!(error.name, "OffingError");
    assert_eq!(error.code.as_deref(), Some("invalid-argument"));
    assert_eq!(
        error.message,
        "The pull request needs a clean working tree."
    );
    assert_eq!(boundary.calls.len(), 2);

    let mut boundary = FakeBoundary::new();
    boundary
        .github_queue
        .push_back(Ok(json!({ "default_branch": "main" })));
    boundary.git_queue.push_back(Ok(String::new()));
    boundary
        .git_queue
        .push_back(Ok("remote123\trefs/heads/main\n".into()));
    boundary.git_queue.push_back(Ok("local456\n".into()));
    let error = publish_upgrade(&plan_value, &target, &mut boundary).unwrap_err();
    assert_eq!(error.name, "OffingError");
    assert_eq!(error.code.as_deref(), Some("invalid-argument"));
    assert_eq!(
        error.message,
        "Check out the latest main from origin first."
    );

    let null_api =
        json!({ "root": root.string(), "repository": "o/r", "token": "t", "apiUrl": null });
    let mut boundary = FakeBoundary::new();
    boundary
        .github_queue
        .push_back(Ok(json!({ "default_branch": "main" })));
    boundary.git_queue.push_back(Ok(" M file\n".into()));
    let _ = publish_upgrade(&plan_value, &null_api, &mut boundary);
    assert_eq!(boundary.apis[0].api_url, "https://api.github.com");
}

#[test]
fn commit_and_push_restores_the_checkout_when_writing_fails() {
    let root = TempDir::new("publish-write-fail");
    fs::write(root.path().join("Dockerfile"), "old").unwrap();
    std::fs::create_dir(root.path().join("dir")).unwrap();
    let mut boundary = FakeBoundary::new();
    base_setup(&mut boundary, "abc");
    boundary.git_queue.push_back(Ok("main\n".into()));
    boundary.git_queue.push_back(Ok(String::new())); // checkout detach
    boundary.git_queue.push_back(Ok(String::new())); // reset in finally
    boundary.git_queue.push_back(Ok("main\n".into())); // checkout original in finally
    let target = json!({ "root": root.string(), "repository": "o/r", "token": "t" });
    let plan_value = json!({
        "name": "x",
        "version": "1",
        "changes": [{ "path": "dir", "before": "", "after": "x" }],
        "refusals": [],
        "warnings": []
    });
    let error = publish_upgrade(&plan_value, &target, &mut boundary).unwrap_err();
    assert_eq!(error.name, "OffingError");
    assert_eq!(error.code.as_deref(), Some("invalid-argument"));
    assert_eq!(error.message, "dir is not a regular file.");
    assert!(
        boundary
            .calls
            .iter()
            .any(|call| call.starts_with("git reset -q --hard"))
    );
    assert!(
        boundary
            .calls
            .iter()
            .any(|call| call == &format!("git checkout -q main [{}]", root.string().len()))
    );
    assert!(
        !boundary
            .calls
            .iter()
            .any(|call| call.starts_with("git add"))
    );
    assert!(boundary.pushed.is_empty());
    assert_eq!(
        fs::read_to_string(root.path().join("Dockerfile")).unwrap(),
        "old"
    );
}

#[test]
fn write_changes_checks_every_path_before_writing_any() {
    let root = TempDir::new("write-changes");
    fs::write(root.path().join("good.txt"), "old").unwrap();
    std::fs::create_dir(root.path().join("dir")).unwrap();
    let changes = vec![
        json!({ "path": "good.txt", "before": "old", "after": "new" }),
        json!({ "path": "dir", "before": "", "after": "x" }),
    ];
    let error = write_changes(&root.string(), &changes).unwrap_err();
    assert_eq!(error.code.as_deref(), Some("invalid-argument"));
    assert_eq!(error.message, "dir is not a regular file.");
    assert_eq!(
        fs::read_to_string(root.path().join("good.txt")).unwrap(),
        "old"
    );
    write_changes(
        &root.string(),
        &[json!({ "path": "good.txt", "before": "old", "after": "new" })],
    )
    .unwrap();
    assert_eq!(
        fs::read_to_string(root.path().join("good.txt")).unwrap(),
        "new"
    );
}

#[test]
fn render_body_formats_sections_notes_and_code_spans() {
    let minimal = json!({
        "name": "x",
        "version": "1",
        "changes": [],
        "refusals": [],
        "warnings": []
    });
    assert_eq!(
        render_body(&minimal),
        "Upgrades `x` to `1`, as requested with `offing upgrade`.\n\nOffing did not run your tests; review the diff and the checks before merging."
    );
    let full = json!({
        "name": "a`b",
        "version": "1\n2",
        "changes": [{ "path": "a`b\nc.ts", "before": "", "after": "" }],
        "refusals": ["left\talone"],
        "warnings": ["careful"],
        "note": "  note\ttext\n  "
    });
    assert_eq!(
        render_body(&full),
        "Upgrades `a b` to `1 2`, as requested with `offing upgrade`.\n\n`note text`\n\n## Warning: this target has a lifecycle problem\n\n- `careful`\n\n## Changed files\n\n- `a b c.ts`\n\n## Left for you\n\n- `left alone`\n\nOffing did not run your tests; review the diff and the checks before merging."
    );
    let empty_note = json!({
        "name": "x",
        "version": "1",
        "changes": [],
        "refusals": [],
        "warnings": [],
        "note": ""
    });
    assert_eq!(
        render_body(&empty_note),
        "Upgrades `x` to `1`, as requested with `offing upgrade`.\n\n``\n\nOffing did not run your tests; review the diff and the checks before merging."
    );
}

#[test]
fn commit_and_push_uses_original_head_and_no_identity_flags() {
    let root = TempDir::new("commit-push");
    fs::write(root.path().join("a.txt"), "old").unwrap();
    let mut boundary = FakeBoundary::new();
    boundary.git_queue.push_back(Ok("HEAD\n".into()));
    boundary.git_queue.push_back(Ok("abc123\n".into()));
    boundary.git_queue.push_back(Ok(String::new()));
    boundary.git_queue.push_back(Ok(String::new()));
    boundary.git_queue.push_back(Ok(String::new()));
    boundary.git_queue.push_back(Ok(String::new()));
    boundary.git_queue.push_back(Ok("abc123\n".into()));
    let target = json!({ "root": root.string() });
    let changes = vec![json!({ "path": "a.txt", "before": "old", "after": "new" })];
    let mut pushed = false;
    commit_and_push(
        &target,
        &changes,
        "msg",
        &mut boundary,
        |_boundary, _root| {
            pushed = true;
            Ok(())
        },
    )
    .unwrap();
    assert!(pushed);
    assert!(
        boundary
            .calls
            .iter()
            .any(|call| call.starts_with("git commit -q -m msg ["))
    );
    assert!(
        boundary
            .calls
            .iter()
            .any(|call| call == &format!("git checkout -q abc123 [{}]", root.string().len()))
    );
    assert_eq!(
        fs::read_to_string(root.path().join("a.txt")).unwrap(),
        "new"
    );
}
