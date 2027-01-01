//! Port of `src/actions-rescue.ts`.

use std::process::Command;
use std::sync::OnceLock;

use serde::Deserialize;
use serde_json::{Value, json};
use url::Url;

use crate::port::collation::locale_compare;
use crate::port::detectors::github_actions::GitHubActionsDetector;
use crate::port::engine::detect::EngineDetector;
use crate::port::engine::index::{ScanOptions, scan_repository};
use crate::port::fleet::host::{FleetHost, FleetHostError};
use crate::port::fleet::index::matches;
use crate::port::fleet::remote::{RemoteOptions, github_fleet_host};
use crate::port::offing_error::js_number_to_string;
use crate::port::required::{CoreResult, JsError, js_string, js_trim};
use crate::types::{DetectorContext, DetectorFinding, DetectorInputs, ScanResult};

pub const RESCUE_BRANCH: &str = "offing/actions-rescue";
pub const RESCUE_TITLE: &str = "Offing: rescue GitHub Actions workflows";
/// Kept here until `src/action-fix-pr.ts` is wired; the baseline value is a constant.
pub const BOT_EMAIL: &str = "41898282+github-actions[bot]@users.noreply.github.com";

#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RescueAccess {
    pub token: String,
    #[serde(default)]
    pub api_url: Option<String>,
    /// Git server origin, for example https://github.com.
    #[serde(default)]
    pub origin: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RescueSelection {
    #[serde(default)]
    pub repositories: Option<Vec<String>>,
    #[serde(default)]
    pub include: Option<Vec<String>>,
    #[serde(default)]
    pub exclude: Option<Vec<String>>,
    #[serde(default)]
    pub include_forks: Option<bool>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ActionSource {
    pub api_url: Option<String>,
    pub token: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct FixPullRequestTarget {
    pub api_url: String,
    pub repository: String,
    pub token: String,
    pub root: String,
    pub base_branch: String,
    pub branch: String,
    pub title: String,
    pub detectors: Option<Vec<String>>,
    pub plan: Value,
}

pub type CheckoutPlan<'a> = dyn Fn(&ScanResult, &ActionSource) -> CoreResult<Value> + 'a;

pub struct CheckoutPublication<'a> {
    pub branch: String,
    pub title: String,
    pub detectors: Option<Vec<String>>,
    pub plan: Box<CheckoutPlan<'a>>,
}

/// Git invocation boundary. Production runs the host `git` binary.
pub trait GitRunner: Send + Sync {
    fn run(&self, cwd: Option<&str>, args: &[String]) -> CoreResult<String>;
}

pub struct ProcessGit;

impl GitRunner for ProcessGit {
    fn run(&self, cwd: Option<&str>, args: &[String]) -> CoreResult<String> {
        let mut command = Command::new("git");
        if let Some(cwd) = cwd {
            command.current_dir(cwd);
        }
        command.args(args);
        let output = command.output().map_err(|error| {
            JsError::error(format!("Command failed: git {}\n{error}", args.join(" ")))
        })?;
        if !output.status.success() {
            let stderr = js_trim(&String::from_utf8_lossy(&output.stderr)).to_owned();
            let mut message = format!("Command failed: git {}", args.join(" "));
            if !stderr.is_empty() {
                message.push('\n');
                message.push_str(&stderr);
            }
            return Err(JsError::error(message));
        }
        Ok(js_trim(&String::from_utf8_lossy(&output.stdout)).to_owned())
    }
}

/// GitHub calls deferred to `src/action-fix-pr.ts`.
pub trait RescueHost: Send + Sync {
    fn default_branch(&self, target: &FixPullRequestTarget) -> CoreResult<Option<String>>;
    fn publish_fix_pull_request(
        &self,
        result: &ScanResult,
        target: &FixPullRequestTarget,
    ) -> CoreResult<Value>;
}

pub struct DeferredRescueHost;

fn deferred(module: &str, function: &str) -> JsError {
    JsError::error(format!("deferred: {module}::{function} is not wired yet"))
}

impl RescueHost for DeferredRescueHost {
    fn default_branch(&self, _target: &FixPullRequestTarget) -> CoreResult<Option<String>> {
        Err(deferred("action-fix-pr", "githubRequest"))
    }

    fn publish_fix_pull_request(
        &self,
        _result: &ScanResult,
        _target: &FixPullRequestTarget,
    ) -> CoreResult<Value> {
        Err(deferred("action-fix-pr", "publishFixPullRequest"))
    }
}

/// Repository scan boundary. Production uses the engine with the requested detectors.
pub trait RepositoryScanner: Send + Sync {
    fn scan(&self, root: &str, detectors: Option<&[String]>) -> CoreResult<ScanResult>;
}

struct GitHubActionsEngineDetector;

impl EngineDetector for GitHubActionsEngineDetector {
    fn id(&self) -> &str {
        "github-actions"
    }

    fn version(&self) -> Option<&str> {
        Some("8")
    }

    fn inputs(&self) -> Option<&DetectorInputs> {
        static INPUTS: OnceLock<DetectorInputs> = OnceLock::new();
        Some(INPUTS.get_or_init(|| DetectorInputs {
            file_names: Some(vec!["action.yml".into(), "action.yaml".into()]),
            extensions: None,
            directories: Some(vec![".github/workflows".into()]),
            source_extensions: None,
        }))
    }

    fn scan(&self, context: &DetectorContext) -> CoreResult<Vec<DetectorFinding>> {
        GitHubActionsDetector.scan(context)
    }
}

pub struct EngineScanner;

impl RepositoryScanner for EngineScanner {
    fn scan(&self, root: &str, detectors: Option<&[String]>) -> CoreResult<ScanResult> {
        let Some(detectors) = detectors else {
            return Err(deferred("detectors/index", "builtInDetectors"));
        };
        if detectors.iter().any(|id| id != "github-actions") {
            return Err(deferred("detectors/index", "builtInDetectors"));
        }
        let detector = GitHubActionsEngineDetector;
        let mut options = ScanOptions {
            no_cache: Some(true),
            ..ScanOptions::default()
        };
        scan_repository(root, &[&detector], Some(&mut options))
    }
}

pub struct RescueRuntime<'a> {
    pub git: &'a dyn GitRunner,
    pub host: &'a dyn RescueHost,
    pub scanner: &'a dyn RepositoryScanner,
}

impl Default for RescueRuntime<'_> {
    fn default() -> Self {
        static GIT: ProcessGit = ProcessGit;
        static HOST: DeferredRescueHost = DeferredRescueHost;
        static SCANNER: EngineScanner = EngineScanner;
        Self {
            git: &GIT,
            host: &HOST,
            scanner: &SCANNER,
        }
    }
}

/// ```typescript
/// originRepository(url: string, origin = "https://github.com"): string | undefined
/// ```
pub fn origin_repository(url: &str, origin: Option<&str>) -> CoreResult<Option<String>> {
    let origin = origin.unwrap_or("https://github.com");
    let parsed = Url::parse(origin)
        .map_err(|error| JsError::type_error(format!("Invalid URL: {origin} ({error})")))?;
    let host = match parsed.host_str() {
        Some(host) => {
            let mut host = host.to_owned();
            if let Some(port) = parsed.port() {
                host.push(':');
                host.push_str(&port.to_string());
            }
            host
        }
        None => String::new(),
    };
    let escaped = host.replace('.', r"\.");
    let pattern = format!(
        r"^(?:https://(?:[^@/]+@)?|ssh://git@|git@){escaped}[/:]([A-Za-z0-9_.\-]+/[A-Za-z0-9_.\-]+?)(?:\.git)?/?$"
    );
    let pattern = regex::Regex::new(&pattern).map_err(|error| JsError::error(error.to_string()))?;
    Ok(pattern
        .captures(url)
        .and_then(|captures| captures.get(1))
        .map(|matched| matched.as_str().to_owned()))
}

fn invalid_argument(message: impl Into<String>) -> JsError {
    JsError::new("OffingError", message).with_code("invalid-argument")
}

/// ```typescript
/// assertPublishable(root: string, baseBranch: string, branch = RESCUE_BRANCH): Promise<void>
/// ```
pub fn assert_publishable(root: &str, base_branch: &str, branch: Option<&str>) -> CoreResult<()> {
    assert_publishable_with(root, base_branch, branch, &ProcessGit)
}

pub fn assert_publishable_with(
    root: &str,
    base_branch: &str,
    branch: Option<&str>,
    git: &dyn GitRunner,
) -> CoreResult<()> {
    let branch = branch.unwrap_or(RESCUE_BRANCH);
    let args = |values: &[&str]| -> Vec<String> {
        values.iter().map(|value| (*value).to_owned()).collect()
    };
    if !git
        .run(Some(root), &args(&["rev-parse", "--show-prefix"]))?
        .is_empty()
    {
        return Err(invalid_argument("Run the rescue from the repository root."));
    }
    if !git
        .run(
            Some(root),
            &args(&["status", "--porcelain", "--untracked-files=all"]),
        )?
        .is_empty()
    {
        return Err(invalid_argument(
            "Commit or remove local changes before the rescue.",
        ));
    }
    let ref_name = format!("refs/heads/{base_branch}");
    let remote_output = git.run(
        Some(root),
        &args(&["ls-remote", "--refs", "origin", &ref_name]),
    )?;
    let remote = remote_output.split('\t').next().unwrap_or("");
    let head = git.run(Some(root), &args(&["rev-parse", "HEAD"]))?;
    if remote != head {
        return Err(invalid_argument(format!(
            "Check out the latest {base_branch} from origin before the rescue."
        )));
    }
    if git
        .run(Some(root), &args(&["branch", "--list", branch]))?
        .is_empty()
    {
        return Ok(());
    }
    let range = format!("HEAD..refs/heads/{branch}");
    let authors = git.run(Some(root), &args(&["log", "--format=%ce", &range]))?;
    if authors
        .split('\n')
        .any(|email| !email.is_empty() && email != BOT_EMAIL)
    {
        return Err(invalid_argument(format!(
            "The local {branch} branch has commits of its own."
        )));
    }
    Ok(())
}

fn function_result_plan(result: &ScanResult, source: &ActionSource) -> CoreResult<Value> {
    let _ = (result, source);
    Err(deferred("fix/action-inputs", "planCheckedFixes"))
}

/// ```typescript
/// rescueCheckout(root: string, repository: string, access: RescueAccess, publication: CheckoutPublication = RESCUE): Promise<RescueOutcome>
/// ```
pub fn rescue_checkout(root: &str, repository: &str, access: &RescueAccess) -> CoreResult<Value> {
    let publication = CheckoutPublication {
        branch: RESCUE_BRANCH.into(),
        title: RESCUE_TITLE.into(),
        detectors: Some(vec!["github-actions".into()]),
        plan: Box::new(function_result_plan),
    };
    rescue_checkout_with(
        root,
        repository,
        access,
        &publication,
        &RescueRuntime::default(),
    )
}

pub fn rescue_checkout_with(
    root: &str,
    repository: &str,
    access: &RescueAccess,
    publication: &CheckoutPublication,
    runtime: &RescueRuntime,
) -> CoreResult<Value> {
    let api_url = access
        .api_url
        .clone()
        .unwrap_or_else(|| "https://api.github.com".into());
    let base_branch = runtime.host.default_branch(&FixPullRequestTarget {
        api_url: api_url.clone(),
        repository: repository.to_owned(),
        token: access.token.clone(),
        root: root.to_owned(),
        base_branch: String::new(),
        branch: publication.branch.clone(),
        title: publication.title.clone(),
        detectors: publication.detectors.clone(),
        plan: Value::Null,
    })?;
    let Some(base_branch) = base_branch else {
        return Err(JsError::error(format!(
            "GitHub named no default branch for {repository}."
        )));
    };
    assert_publishable_with(root, &base_branch, Some(&publication.branch), runtime.git)?;
    let head = runtime.git.run(
        Some(root),
        &["rev-parse".into(), "--abbrev-ref".into(), "HEAD".into()],
    )?;
    let original = if head == "HEAD" {
        runtime
            .git
            .run(Some(root), &["rev-parse".into(), "HEAD".into()])?
    } else {
        head
    };
    let result = runtime
        .scanner
        .scan(root, publication.detectors.as_deref())?;
    let source = ActionSource {
        api_url: Some(api_url.clone()),
        token: Some(access.token.clone()),
    };
    let plan = (publication.plan)(&result, &source)?;
    let refusals = plan
        .get("refusals")
        .cloned()
        .unwrap_or_else(|| Value::Array(Vec::new()));
    let mut target = FixPullRequestTarget {
        api_url,
        repository: repository.to_owned(),
        token: access.token.clone(),
        root: root.to_owned(),
        base_branch,
        branch: publication.branch.clone(),
        title: publication.title.clone(),
        detectors: publication.detectors.clone(),
        plan,
    };
    let _ = &mut target;
    let outcome = runtime.host.publish_fix_pull_request(&result, &target);
    let restore = runtime
        .git
        .run(Some(root), &["checkout".into(), "-q".into(), original]);
    restore?;
    let mut outcome = outcome?;
    let object = outcome.as_object_mut().ok_or_else(|| {
        JsError::error("Fix pull request publication returned an invalid outcome.")
    })?;
    object.insert("repository".into(), Value::String(repository.to_owned()));
    object.insert("refusals".into(), refusals);
    Ok(outcome)
}

/// Git reads the credential from the environment, so it is never written to disk or placed in an argument list.
pub struct AuthRestore {
    saved: [(&'static str, Option<std::ffi::OsString>); 3],
    restored: bool,
}

impl AuthRestore {
    pub fn restore(&mut self) {
        if self.restored {
            return;
        }
        self.restored = true;
        for (name, previous) in &self.saved {
            // SAFETY: the baseline mutates the process environment around git invocations.
            unsafe {
                match previous {
                    Some(value) => std::env::set_var(name, value),
                    None => std::env::remove_var(name),
                }
            }
        }
    }
}

impl Drop for AuthRestore {
    fn drop(&mut self) {
        self.restore();
    }
}

pub fn authenticate(origin: &str, token: &str) -> AuthRestore {
    const NAMES: [&str; 3] = ["GIT_CONFIG_COUNT", "GIT_CONFIG_KEY_0", "GIT_CONFIG_VALUE_0"];
    let saved = NAMES.map(|name| (name, std::env::var_os(name)));
    let header = encode_base64(format!("x-access-token:{token}").as_bytes());
    // SAFETY: the baseline mutates the process environment around git invocations.
    unsafe {
        std::env::set_var("GIT_CONFIG_COUNT", "1");
        std::env::set_var("GIT_CONFIG_KEY_0", format!("http.{origin}/.extraheader"));
        std::env::set_var(
            "GIT_CONFIG_VALUE_0",
            format!("Authorization: Basic {header}"),
        );
    }
    AuthRestore {
        saved,
        restored: false,
    }
}

fn make_temp_directory(prefix: &str) -> CoreResult<String> {
    use std::sync::atomic::{AtomicU64, Ordering};
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let base = std::env::temp_dir();
    loop {
        let count = COUNTER.fetch_add(1, Ordering::SeqCst);
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|duration| duration.as_nanos())
            .unwrap_or(0);
        let path = base.join(format!("{prefix}{}-{count}-{nanos}", std::process::id()));
        let mut builder = std::fs::DirBuilder::new();
        #[cfg(unix)]
        {
            use std::os::unix::fs::DirBuilderExt;
            builder.mode(0o700);
        }
        match builder.create(&path) {
            Ok(()) => return Ok(path.to_string_lossy().into_owned()),
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(JsError::error(error.to_string())),
        }
    }
}

#[cfg(test)]
pub(crate) fn support_temp_directory(prefix: &str) -> CoreResult<String> {
    make_temp_directory(prefix)
}

pub fn rescue_clone(repository: &str, access: &RescueAccess) -> CoreResult<Value> {
    let publication = CheckoutPublication {
        branch: RESCUE_BRANCH.into(),
        title: RESCUE_TITLE.into(),
        detectors: Some(vec!["github-actions".into()]),
        plan: Box::new(function_result_plan),
    };
    rescue_clone_with(repository, access, &publication, &RescueRuntime::default())
}

pub fn rescue_clone_with(
    repository: &str,
    access: &RescueAccess,
    publication: &CheckoutPublication,
    runtime: &RescueRuntime,
) -> CoreResult<Value> {
    let directory = make_temp_directory("offing-rescue-")?;
    let result = (|| -> CoreResult<Value> {
        let origin = access.origin.as_deref().unwrap_or("https://github.com");
        let url = format!("{origin}/{repository}.git");
        runtime.git.run(
            None,
            &[
                "clone".into(),
                "-q".into(),
                "--depth=1".into(),
                "--no-tags".into(),
                url,
                directory.clone(),
            ],
        )?;
        rescue_checkout_with(&directory, repository, access, publication, runtime)
    })();
    let _ = std::fs::remove_dir_all(&directory);
    result
}

pub fn rescue_organization(
    namespace: &str,
    access: &RescueAccess,
    selection: Option<&RescueSelection>,
) -> CoreResult<Value> {
    let api = access
        .api_url
        .clone()
        .filter(|value| !value.is_empty())
        .map(|value| format!("{value}/"));
    let host = github_fleet_host(
        Some(&access.token),
        RemoteOptions {
            api,
            ..RemoteOptions::default()
        },
    )
    .map_err(|error| JsError::error(error.message))?;
    let publication = CheckoutPublication {
        branch: RESCUE_BRANCH.into(),
        title: RESCUE_TITLE.into(),
        detectors: Some(vec!["github-actions".into()]),
        plan: Box::new(function_result_plan),
    };
    rescue_organization_with(
        namespace,
        access,
        selection,
        &host,
        &publication,
        &RescueRuntime::default(),
    )
}

pub fn rescue_organization_with(
    namespace: &str,
    access: &RescueAccess,
    selection: Option<&RescueSelection>,
    host: &dyn FleetHost,
    publication: &CheckoutPublication,
    runtime: &RescueRuntime,
) -> CoreResult<Value> {
    let repositories = host
        .list_repositories(namespace)
        .map_err(|error: FleetHostError| JsError::error(error.message))?;
    let selection = selection.cloned().unwrap_or_default();
    let mut names: Vec<String> = repositories
        .into_iter()
        .filter(|repo| !repo.archived && !repo.disabled)
        .filter(|repo| {
            repo.default_branch
                .as_deref()
                .is_some_and(|branch| !branch.is_empty())
        })
        .filter(|repo| selection.include_forks == Some(true) || !repo.fork)
        .filter(|repo| {
            selection
                .repositories
                .as_ref()
                .is_none_or(|list| list.contains(&repo.name))
        })
        .filter(|repo| {
            selection
                .include
                .as_deref()
                .filter(|patterns| !patterns.is_empty())
                .is_none_or(|patterns| matches(&repo.name, Some(patterns)))
        })
        .filter(|repo| !matches(&repo.name, selection.exclude.as_deref()))
        .map(|repo| repo.name)
        .collect();
    names.sort_by(|left, right| locale_compare(left, right));
    let mut results = Vec::new();
    let mut failures = Vec::new();
    let restore = authenticate(
        access.origin.as_deref().unwrap_or("https://github.com"),
        &access.token,
    );
    let _keep = restore;
    for repository in names {
        match rescue_clone_with(&repository, access, publication, runtime) {
            Ok(outcome) => results.push(outcome),
            Err(error) => failures.push(json!({
                "repository": repository,
                "reason": error.message,
            })),
        }
    }
    Ok(json!({
        "results": results,
        "failures": failures,
    }))
}

/// The lines a person reads for one repository: the pull request, then everything left for them to change.
pub fn describe_rescue(outcome: &Value) -> String {
    let repository = outcome
        .get("repository")
        .map(|value| js_string(Some(value)))
        .unwrap_or_else(|| "undefined".into());
    let status = outcome
        .get("status")
        .map(|value| js_string(Some(value)))
        .unwrap_or_else(|| "undefined".into());
    let number = outcome.get("number");
    let change = match number {
        None => String::new(),
        Some(number) => {
            let number_text = js_string(Some(number));
            let url = outcome
                .get("url")
                .filter(|value| !value.is_null())
                .and_then(Value::as_str)
                .map(str::to_owned)
                .unwrap_or_else(|| format!("#{number_text}"));
            let fixes = outcome
                .get("fixes")
                .map(|value| match value {
                    Value::Number(number) => number
                        .as_f64()
                        .map(js_number_to_string)
                        .unwrap_or_else(|| js_string(Some(value))),
                    other => js_string(Some(other)),
                })
                .unwrap_or_else(|| "undefined".into());
            format!(" pull request {url} ({fixes} fixed)")
        }
    };
    let mut lines = vec![format!("{repository}: {status}{change}")];
    if let Some(refusals) = outcome.get("refusals").and_then(Value::as_array) {
        for refusal in refusals {
            let path = refusal
                .get("path")
                .map(|value| js_string(Some(value)))
                .unwrap_or_else(|| "undefined".into());
            let reason = refusal
                .get("reason")
                .map(|value| js_string(Some(value)))
                .unwrap_or_else(|| "undefined".into());
            let line = match refusal.get("line") {
                Some(Value::Number(number)) => number
                    .as_f64()
                    .filter(|value| *value != 0.0 && value.is_finite())
                    .map(|value| format!(":{}", js_number_to_string(value)))
                    .unwrap_or_default(),
                Some(Value::String(text)) if !text.is_empty() => format!(":{text}"),
                _ => String::new(),
            };
            lines.push(format!("  warning: {path}{line}: {reason}"));
        }
    }
    lines.join("\n")
}

fn encode_base64(bytes: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    for chunk in bytes.chunks(3) {
        let a = u32::from(chunk[0]);
        let b = u32::from(*chunk.get(1).unwrap_or(&0));
        let c = u32::from(*chunk.get(2).unwrap_or(&0));
        let value = (a << 16) | (b << 8) | c;
        out.push(TABLE[((value >> 18) & 63) as usize] as char);
        out.push(TABLE[((value >> 12) & 63) as usize] as char);
        if chunk.len() > 1 {
            out.push(TABLE[((value >> 6) & 63) as usize] as char);
        } else {
            out.push('=');
        }
        if chunk.len() > 2 {
            out.push(TABLE[(value & 63) as usize] as char);
        } else {
            out.push('=');
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::port::fleet::host::FleetRepository;
    use serde_json::json;
    use std::path::Path;
    use std::sync::Mutex;

    static ENV_LOCK: Mutex<()> = Mutex::new(());

    fn temp_dir(prefix: &str) -> String {
        make_temp_directory(prefix).expect("temp directory")
    }

    fn run_git(cwd: &str, args: &[&str]) {
        let status = Command::new("git")
            .current_dir(cwd)
            .args(args)
            .status()
            .expect("run git");
        assert!(status.success(), "git {args:?} failed");
    }

    struct Repository {
        root: String,
        server: String,
    }

    impl Drop for Repository {
        fn drop(&mut self) {
            if let Some(parent) = Path::new(&self.root).parent() {
                let _ = std::fs::remove_dir_all(parent);
            }
        }
    }

    fn repository() -> Repository {
        let directory = temp_dir("offing-rescue-test-");
        let server = Url::from_directory_path(&directory)
            .expect("file url")
            .to_string()
            .trim_end_matches('/')
            .to_owned();
        let remote = format!("{directory}/o/r.git");
        let root = format!("{directory}/work");
        run_git(&directory, &["init", "--bare", "-q", "-b", "main", &remote]);
        run_git(
            &directory,
            &["clone", "-q", &format!("{server}/o/r.git"), &root],
        );
        run_git(&root, &["config", "core.autocrlf", "false"]);
        std::fs::create_dir_all(format!("{root}/.github/workflows")).unwrap();
        std::fs::write(
            format!("{root}/.github/workflows/ci.yml"),
            "on: push\njobs:\n  test:\n    runs-on: ubuntu-latest\n    steps:\n      - run: echo hi\n",
        )
        .unwrap();
        run_git(&root, &["add", "."]);
        run_git(
            &root,
            &[
                "-c",
                "user.name=t",
                "-c",
                "user.email=t@example.com",
                "commit",
                "-q",
                "-m",
                "init",
            ],
        );
        run_git(&root, &["push", "-q", "origin", "HEAD:main"]);
        Repository { root, server }
    }

    fn scan_result(root: &str) -> ScanResult {
        serde_json::from_value(json!({
            "schemaVersion": "offing.scan.v1",
            "root": root,
            "scannedAt": "2026-01-01T00:00:00.000Z",
            "findings": [],
            "diagnostics": []
        }))
        .unwrap()
    }

    struct MockScanner;

    impl RepositoryScanner for MockScanner {
        fn scan(&self, root: &str, _detectors: Option<&[String]>) -> CoreResult<ScanResult> {
            Ok(scan_result(root))
        }
    }

    struct RecordingHost {
        branches: std::collections::HashMap<String, Option<String>>,
        outcome: Value,
        captured: Mutex<Vec<FixPullRequestTarget>>,
    }

    impl RescueHost for RecordingHost {
        fn default_branch(&self, target: &FixPullRequestTarget) -> CoreResult<Option<String>> {
            Ok(self.branches.get(&target.repository).cloned().flatten())
        }

        fn publish_fix_pull_request(
            &self,
            _result: &ScanResult,
            target: &FixPullRequestTarget,
        ) -> CoreResult<Value> {
            self.captured.lock().unwrap().push(target.clone());
            Ok(self.outcome.clone())
        }
    }

    fn plan_with_refusal() -> Value {
        json!({
            "patches": [],
            "refusals": [{
                "fixer": "github-actions",
                "findingId": "f1",
                "ruleId": "r1",
                "path": ".github/workflows/ci.yml",
                "line": 8,
                "reason": "needs a migration"
            }]
        })
    }

    fn publication_with_refusal<'a>() -> CheckoutPublication<'a> {
        CheckoutPublication {
            branch: RESCUE_BRANCH.into(),
            title: RESCUE_TITLE.into(),
            detectors: Some(vec!["github-actions".into()]),
            plan: Box::new(|_, _| Ok(plan_with_refusal())),
        }
    }

    #[test]
    fn origins_on_the_expected_server_name_a_repository() {
        assert_eq!(
            origin_repository("git@github.com:o/r.git", None).unwrap(),
            Some("o/r".into())
        );
        assert_eq!(
            origin_repository("https://github.com/o/r", None).unwrap(),
            Some("o/r".into())
        );
        assert_eq!(
            origin_repository("ssh://git@github.com/o/r.git", None).unwrap(),
            Some("o/r".into())
        );
        assert_eq!(
            origin_repository("https://github.com.evil.example/o/r", None).unwrap(),
            None
        );
        assert_eq!(
            origin_repository("git@gitlab.com:o/r.git", None).unwrap(),
            None
        );
    }

    #[test]
    fn publishable_checkout_must_be_clean_and_match_origin() {
        let repo = repository();
        assert_publishable(&repo.root, "main", None).unwrap();
        std::fs::write(format!("{}/draft.txt", repo.root), "local work\n").unwrap();
        let dirty = assert_publishable(&repo.root, "main", None).unwrap_err();
        assert_eq!(
            dirty.message,
            "Commit or remove local changes before the rescue."
        );
        assert_eq!(dirty.code.as_deref(), Some("invalid-argument"));
        std::fs::remove_file(format!("{}/draft.txt", repo.root)).unwrap();
        run_git(
            &repo.root,
            &[
                "-c",
                "user.name=t",
                "-c",
                "user.email=t@example.com",
                "commit",
                "-q",
                "--allow-empty",
                "-m",
                "local",
            ],
        );
        let behind = assert_publishable(&repo.root, "main", None).unwrap_err();
        assert_eq!(
            behind.message,
            "Check out the latest main from origin before the rescue."
        );
        run_git(&repo.root, &["push", "-q", "origin", "HEAD:main"]);
        run_git(&repo.root, &["branch", "offing/actions-rescue"]);
        run_git(&repo.root, &["checkout", "-q", "offing/actions-rescue"]);
        run_git(
            &repo.root,
            &[
                "-c",
                "user.name=t",
                "-c",
                "user.email=t@example.com",
                "commit",
                "-q",
                "--allow-empty",
                "-m",
                "own",
            ],
        );
        run_git(&repo.root, &["checkout", "-q", "main"]);
        let own = assert_publishable(&repo.root, "main", None).unwrap_err();
        assert_eq!(
            own.message,
            "The local offing/actions-rescue branch has commits of its own."
        );
    }

    #[test]
    fn rescue_checkout_scans_plans_publishes_and_restores_the_checkout() {
        let repo = repository();
        let host = RecordingHost {
            branches: std::collections::HashMap::from([(
                "o/r".to_string(),
                Some("main".to_string()),
            )]),
            outcome: json!({
                "status": "opened",
                "fixes": 2,
                "number": 1,
                "url": "https://github.com/o/r/pull/1"
            }),
            captured: Mutex::new(Vec::new()),
        };
        let scanner = MockScanner;
        let publication = publication_with_refusal();
        let runtime = RescueRuntime {
            git: &ProcessGit,
            host: &host,
            scanner: &scanner,
        };
        let outcome = rescue_checkout_with(
            &repo.root,
            "o/r",
            &RescueAccess {
                token: "t".into(),
                api_url: None,
                origin: Some(repo.server.clone()),
            },
            &publication,
            &runtime,
        )
        .unwrap();
        assert_eq!(outcome["status"], "opened");
        assert_eq!(outcome["repository"], "o/r");
        assert_eq!(outcome["refusals"][0]["line"], 8);
        let captured = host.captured.lock().unwrap();
        assert_eq!(captured.len(), 1);
        assert_eq!(captured[0].base_branch, "main");
        assert_eq!(captured[0].branch, RESCUE_BRANCH);
        assert_eq!(captured[0].api_url, "https://api.github.com");
        assert_eq!(captured[0].title, RESCUE_TITLE);
        assert_eq!(
            captured[0].detectors,
            Some(vec!["github-actions".to_string()])
        );
        drop(captured);
        assert_eq!(
            ProcessGit
                .run(
                    Some(&repo.root),
                    &["rev-parse".into(), "--abbrev-ref".into(), "HEAD".into()]
                )
                .unwrap(),
            "main"
        );
    }

    #[test]
    fn missing_default_branch_is_refused() {
        let repo = repository();
        let host = RecordingHost {
            branches: std::collections::HashMap::new(),
            outcome: json!({"status": "opened", "fixes": 0}),
            captured: Mutex::new(Vec::new()),
        };
        let scanner = MockScanner;
        let publication = publication_with_refusal();
        let runtime = RescueRuntime {
            git: &ProcessGit,
            host: &host,
            scanner: &scanner,
        };
        let error = rescue_checkout_with(
            &repo.root,
            "o/r",
            &RescueAccess {
                token: "t".into(),
                api_url: None,
                origin: Some(repo.server.clone()),
            },
            &publication,
            &runtime,
        )
        .unwrap_err();
        assert_eq!(error.message, "GitHub named no default branch for o/r.");
    }

    #[test]
    fn clone_uses_the_origin_and_cleans_up() {
        let repo = repository();
        let host = RecordingHost {
            branches: std::collections::HashMap::from([(
                "o/r".to_string(),
                Some("main".to_string()),
            )]),
            outcome: json!({"status": "opened", "fixes": 1, "number": 2}),
            captured: Mutex::new(Vec::new()),
        };
        let scanner = MockScanner;
        let publication = publication_with_refusal();
        let runtime = RescueRuntime {
            git: &ProcessGit,
            host: &host,
            scanner: &scanner,
        };
        let outcome = rescue_clone_with(
            "o/r",
            &RescueAccess {
                token: "t".into(),
                api_url: None,
                origin: Some(repo.server.clone()),
            },
            &publication,
            &runtime,
        )
        .unwrap();
        assert_eq!(outcome["status"], "opened");
        let captured = host.captured.lock().unwrap();
        let cloned = Path::new(&captured[0].root);
        assert!(!cloned.exists(), "cloned directory must be removed");
    }

    struct MockFleetHost {
        repositories: Vec<FleetRepository>,
    }

    impl FleetHost for MockFleetHost {
        fn origin(&self) -> &str {
            "https://github.com"
        }

        fn list_repositories(
            &self,
            _namespace: &str,
        ) -> Result<Vec<FleetRepository>, FleetHostError> {
            Ok(self.repositories.clone())
        }

        fn read_default_branch_head(
            &self,
            _repository: &FleetRepository,
        ) -> Result<String, FleetHostError> {
            Err(FleetHostError::new("unused"))
        }

        fn fetch_files_at_commit(
            &self,
            _repository: &FleetRepository,
            _commit: &str,
            _directory: &str,
            _selection: &crate::port::fleet::host::FleetSelection,
        ) -> Result<f64, FleetHostError> {
            Err(FleetHostError::new("unused"))
        }
    }

    fn fleet_repo(name: &str, fork: bool) -> FleetRepository {
        FleetRepository {
            name: name.into(),
            default_branch: Some("main".into()),
            archived: false,
            disabled: false,
            fork,
            topics: Vec::new(),
        }
    }

    #[test]
    fn organization_selects_sorts_and_records_failures() {
        let directory = temp_dir("offing-rescue-org-");
        let server = Url::from_directory_path(&directory)
            .expect("file url")
            .to_string();
        let server = server.trim_end_matches('/').to_owned();
        for name in ["o/b", "o/a"] {
            let remote = format!("{directory}/{name}.git");
            run_git(&directory, &["init", "--bare", "-q", "-b", "main", &remote]);
            let root = format!("{directory}/work-{}", name.replace('/', "-"));
            run_git(
                &directory,
                &["clone", "-q", &format!("{server}/{name}.git"), &root],
            );
            std::fs::write(format!("{root}/file.txt"), "x\n").unwrap();
            run_git(&root, &["add", "."]);
            run_git(
                &root,
                &[
                    "-c",
                    "user.name=t",
                    "-c",
                    "user.email=t@example.com",
                    "commit",
                    "-q",
                    "-m",
                    "init",
                ],
            );
            run_git(&root, &["push", "-q", "origin", "HEAD:main"]);
        }
        let host = MockFleetHost {
            repositories: vec![
                fleet_repo("o/b", false),
                fleet_repo("o/missing", false),
                fleet_repo("o/a", false),
                fleet_repo("o/fork", true),
                fleet_repo("o/old", false),
            ],
        };
        let publication_host = RecordingHost {
            branches: std::collections::HashMap::from([
                ("o/b".to_string(), Some("main".to_string())),
                ("o/a".to_string(), Some("main".to_string())),
                ("o/missing".to_string(), None),
                ("o/fork".to_string(), Some("main".to_string())),
                ("o/old".to_string(), Some("main".to_string())),
            ]),
            outcome: json!({"status": "opened", "fixes": 1, "number": 1}),
            captured: Mutex::new(Vec::new()),
        };
        let scanner = MockScanner;
        let publication = publication_with_refusal();
        let runtime = RescueRuntime {
            git: &ProcessGit,
            host: &publication_host,
            scanner: &scanner,
        };
        let _guard = ENV_LOCK.lock().unwrap();
        let before = std::env::var_os("GIT_CONFIG_VALUE_0");
        let result = rescue_organization_with(
            "o",
            &RescueAccess {
                token: "t".into(),
                api_url: None,
                origin: Some(server),
            },
            Some(&RescueSelection {
                repositories: None,
                include: None,
                exclude: Some(vec!["old".into()]),
                include_forks: None,
            }),
            &host,
            &publication,
            &runtime,
        )
        .unwrap();
        assert_eq!(std::env::var_os("GIT_CONFIG_VALUE_0"), before);
        let results = result["results"].as_array().unwrap();
        assert_eq!(results.len(), 2);
        assert_eq!(results[0]["repository"], "o/a");
        assert_eq!(results[1]["repository"], "o/b");
        let failures = result["failures"].as_array().unwrap();
        assert_eq!(failures.len(), 1);
        assert_eq!(failures[0]["repository"], "o/missing");
        assert!(!failures[0]["reason"].as_str().unwrap().is_empty());
        let _ = std::fs::remove_dir_all(&directory);
    }

    #[test]
    fn authenticate_sets_and_restores_the_git_header_environment() {
        let _guard = ENV_LOCK.lock().unwrap();
        let saved = ["GIT_CONFIG_COUNT", "GIT_CONFIG_KEY_0", "GIT_CONFIG_VALUE_0"]
            .map(|name| (name, std::env::var_os(name)));
        for (name, _) in &saved {
            // SAFETY: the test serializes environment mutations with ENV_LOCK.
            unsafe { std::env::remove_var(name) };
        }
        let mut restore = authenticate("https://github.com", "t");
        assert_eq!(std::env::var("GIT_CONFIG_COUNT").unwrap(), "1");
        assert_eq!(
            std::env::var("GIT_CONFIG_KEY_0").unwrap(),
            "http.https://github.com/.extraheader"
        );
        assert_eq!(
            std::env::var("GIT_CONFIG_VALUE_0").unwrap(),
            "Authorization: Basic eC1hY2Nlc3MtdG9rZW46dA=="
        );
        restore.restore();
        for (name, value) in saved {
            assert_eq!(std::env::var_os(name), value);
            // SAFETY: the test serializes environment mutations with ENV_LOCK.
            unsafe {
                if let Some(value) = value {
                    std::env::set_var(name, value);
                }
            }
        }
    }

    #[test]
    fn describe_rescue_formats_the_pull_request_and_refusals() {
        let text = describe_rescue(&json!({
            "repository": "o/r",
            "status": "opened",
            "fixes": 3,
            "number": 7,
            "url": "https://github.com/o/r/pull/7",
            "refusals": [{
                "path": ".github/workflows/ci.yml",
                "line": 8,
                "reason": "needs a migration"
            }]
        }));
        assert_eq!(
            text,
            "o/r: opened pull request https://github.com/o/r/pull/7 (3 fixed)\n  warning: .github/workflows/ci.yml:8: needs a migration"
        );
        let fallback = describe_rescue(&json!({
            "repository": "o/r",
            "status": "nothing",
            "fixes": 0,
            "number": 2,
            "refusals": [{
                "path": "a.yml",
                "reason": "manual"
            }]
        }));
        assert_eq!(
            fallback,
            "o/r: nothing pull request #2 (0 fixed)\n  warning: a.yml: manual"
        );
        let none = describe_rescue(&json!({
            "repository": "o/r",
            "status": "nothing",
            "fixes": 0,
            "refusals": []
        }));
        assert_eq!(none, "o/r: nothing");
    }
}
