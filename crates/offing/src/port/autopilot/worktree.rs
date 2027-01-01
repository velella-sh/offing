//! Port of `src/autopilot/worktree.ts`.

use std::cell::Cell;
use std::collections::HashSet;
use std::fs::OpenOptions;
use std::io::Write;
use std::path::{Component, Path, PathBuf};
use std::rc::Rc;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use regex::Regex;
use serde_json::{Value, json};
use velella_ebb::validate::js::stringify;

use crate::port::agent_drivers::result::{read_json_file, record};
use crate::port::autopilot::limits::scope::permits_codemod_patches;
use crate::port::autopilot::limits::secrets::child_environments;
use crate::port::autopilot::plan::{
    FixReport, offing_error, process_environment, redact_json, to_js_error,
};
use crate::port::autopilot::state::AUTOPILOT_COMMITTER;
use crate::port::offing_error::{js_join, node_fs_error};
use crate::port::proof::document::checked_autopilot_run;
use crate::port::receipt::{FixVerification, build_receipt_with};
use crate::port::required::{CoreResult, JsError, js_number, js_trim};
use crate::port::verify_result::{VERIFY_RESULT_ARTIFACT, build_verify_result, identify_scan};
use crate::types::{FilePatch, Finding, ScanResult};

pub const RUN_ID_PATTERN: &str = r"^[A-Za-z0-9]{6}$";
const PREFIX: &str = "offing-autopilot-";
const RECORD_NAME: &str = "autopilot-run.v1.json";
const BRANCH_PREFIX: &str = "offing/autopilot/";

pub fn is_run_id(id: &str) -> bool {
    id.len() == 6 && id.bytes().all(|byte| byte.is_ascii_alphanumeric())
}

/// The `git(root, args, input?, env?)` boundary from `src/fix/git.ts`.
pub type RawGit = dyn Fn(&str, &[String], Option<&str>, Option<&Value>) -> CoreResult<String>;
pub type Git = Rc<dyn Fn(&str, &[String]) -> CoreResult<String>>;
pub type GitCall = Rc<dyn Fn(&[String]) -> CoreResult<String>>;

/// The deferred imports of `src/autopilot/worktree.ts`, injectable for recordings and tests.
pub trait WorktreeBackend {
    fn git_runner(&self) -> Rc<RawGit> {
        Rc::new(|_, _, _, _| {
            Err(JsError::error(
                "deferred: src/fix/git.ts git is not wired yet",
            ))
        })
    }
    fn plan_fix_report(&self, _scan: &ScanResult) -> CoreResult<FixReport> {
        Err(JsError::error(
            "deferred: src/fix/index.ts planFixReport is not wired yet",
        ))
    }
    fn render_patches(&self, _patches: &[FilePatch]) -> CoreResult<String> {
        Err(JsError::error(
            "deferred: src/fix/index.ts renderPatches is not wired yet",
        ))
    }
    fn scan_with_builtins(&self, _root: &str, _no_cache: bool) -> CoreResult<ScanResult> {
        Err(JsError::error(
            "deferred: src/scan-builtins.ts scanWithBuiltIns is not wired yet",
        ))
    }
}

pub struct DeferredWorktreeBackend;

impl WorktreeBackend for DeferredWorktreeBackend {}

#[derive(Clone)]
pub struct AutopilotCheckout {
    pub evidence_directory: String,
    pub git: GitCall,
}

impl AutopilotCheckout {
    pub fn call_git(&self, args: &[String]) -> CoreResult<String> {
        (self.git)(args)
    }

    pub fn call_git_str(&self, args: &[&str]) -> CoreResult<String> {
        let owned: Vec<String> = args.iter().map(|arg| (*arg).to_owned()).collect();
        self.call_git(&owned)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunLocation {
    pub directory: String,
    pub tree: String,
    pub record: String,
    pub branch: String,
    pub id: String,
}

impl RunLocation {
    pub fn to_value(&self) -> Value {
        json!({
            "directory": self.directory,
            "tree": self.tree,
            "record": self.record,
            "branch": self.branch,
            "id": self.id,
        })
    }
}

pub struct FoundRun {
    pub root: String,
    pub location: RunLocation,
    pub git: Git,
}

#[derive(Debug)]
pub struct ResumeOutcome {
    pub location: RunLocation,
    pub run: Value,
}

pub struct CodemodOutcome {
    pub scan: ScanResult,
    pub changed: bool,
}

fn fs_error(error: &std::io::Error, action: &str, path: &str) -> JsError {
    to_js_error(node_fs_error(error, action, path))
}

fn write_new_file(path: &str, content: &str) -> CoreResult<()> {
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options
        .open(path)
        .map_err(|error| fs_error(&error, "open", path))?;
    file.write_all(content.as_bytes())
        .map_err(|error| fs_error(&error, "write", path))
}

fn remove_file_force(path: &str) -> CoreResult<()> {
    match std::fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(fs_error(&error, "unlink", path)),
    }
}

fn native_real_path(path: &Path) -> std::io::Result<String> {
    let resolved = std::fs::canonicalize(path)?;
    let text = resolved.to_string_lossy().into_owned();
    #[cfg(windows)]
    {
        if let Some(rest) = text.strip_prefix(r"\\?\UNC\") {
            return Ok(format!(r"\\{rest}"));
        }
        if let Some(rest) = text.strip_prefix(r"\\?\") {
            return Ok(rest.to_owned());
        }
    }
    Ok(text)
}

fn real_tmpdir() -> CoreResult<String> {
    let raw = std::env::temp_dir();
    native_real_path(&raw).or_else(|_| Ok(raw.to_string_lossy().into_owned()))
}

fn random_id_suffix() -> String {
    const ALPHABET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789";
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let count = COUNTER.fetch_add(1, Ordering::SeqCst);
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_nanos() as u64)
        .unwrap_or(0);
    let mut state =
        nanos ^ (u64::from(std::process::id()) << 32) ^ count.wrapping_mul(0x9e37_79b9_7f4a_7c15);
    state |= 1;
    let mut suffix = String::with_capacity(6);
    for _ in 0..6 {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        suffix.push(ALPHABET[(state % ALPHABET.len() as u64) as usize] as char);
    }
    suffix
}

fn mkdtemp(prefix: &str) -> CoreResult<String> {
    let base = real_tmpdir()?;
    for _ in 0..64 {
        let directory = js_join(&[&base, &format!("{prefix}{}", random_id_suffix())]);
        let mut builder = std::fs::DirBuilder::new();
        #[cfg(unix)]
        {
            use std::os::unix::fs::DirBuilderExt;
            builder.mode(0o700);
        }
        match builder.create(&directory) {
            Ok(()) => return Ok(directory),
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(fs_error(&error, "mkdir", &directory)),
        }
    }
    Err(JsError::error("Could not create a temporary directory."))
}

fn restricted_git(raw: &Rc<RawGit>) -> Git {
    let mut environment = child_environments(&process_environment(), "replay", &[]).tests;
    for (key, value) in [
        ("GIT_ALLOW_PROTOCOL", ""),
        ("GIT_TERMINAL_PROMPT", "0"),
        ("GIT_NO_LAZY_FETCH", "1"),
        ("GIT_OPTIONAL_LOCKS", "0"),
    ] {
        environment.insert(key.to_owned(), Value::String(value.to_owned()));
    }
    let env = Value::Object(environment);
    let raw = Rc::clone(raw);
    Rc::new(move |root, args| {
        let mut full = vec![
            "-c".to_owned(),
            "core.fsmonitor=false".to_owned(),
            "-c".to_owned(),
            "submodule.recurse=false".to_owned(),
        ];
        full.extend(args.iter().cloned());
        raw(root, &full, None, Some(&env))
    })
}

fn filter_config_pattern() -> &'static Regex {
    static PATTERN: OnceLock<Regex> = OnceLock::new();
    PATTERN.get_or_init(|| {
        Regex::new(r"(?s)^(filter\..+)\.(?:clean|smudge|process|required)$").unwrap()
    })
}

fn without_filters(git: &Git, root: &str) -> CoreResult<Git> {
    let keys = git(
        root,
        &[
            "config".into(),
            "--null".into(),
            "--name-only".into(),
            "--list".into(),
        ],
    )?;
    let mut seen = HashSet::new();
    let mut filters = Vec::new();
    for key in keys.split('\0') {
        if let Some(captures) = filter_config_pattern().captures(key)
            && let Some(filter) = captures.get(1)
        {
            let filter = filter.as_str().to_owned();
            if seen.insert(filter.clone()) {
                filters.push(filter);
            }
        }
    }
    let mut overrides = Vec::new();
    for filter in filters {
        for setting in ["clean=", "smudge=", "process=", "required=false"] {
            overrides.push("-c".to_owned());
            overrides.push(format!("{filter}.{setting}"));
        }
    }
    let git = Rc::clone(git);
    Ok(Rc::new(move |cwd, args| {
        let mut full = overrides.clone();
        full.extend(args.iter().cloned());
        git(cwd, &full)
    }))
}

fn repository_root(git: &Git, path: &str) -> CoreResult<String> {
    let root = git(path, &["rev-parse".into(), "--show-toplevel".into()]).unwrap_or_default();
    if root.is_empty() {
        return Err(offing_error(
            "invalid-argument",
            "Autopilot requires a Git working tree.",
        ));
    }
    let sliced = if cfg!(windows) && root.ends_with("\r\n") {
        &root[..root.len() - 2]
    } else {
        let mut chars = root.char_indices();
        match chars.next_back() {
            Some((index, _)) => &root[..index],
            None => "",
        }
    };
    native_real_path(Path::new(sliced)).map_err(|error| fs_error(&error, "realpath", sliced))
}

fn dirty_tree_error() -> JsError {
    offing_error(
        "invalid-argument",
        "Autopilot requires a clean working tree. Commit or stash changes first.",
    )
}

fn run_location(directory: &str, id: &str) -> RunLocation {
    RunLocation {
        directory: directory.to_owned(),
        tree: js_join(&[directory, "checkout"]),
        record: js_join(&[directory, RECORD_NAME]),
        branch: format!("{BRANCH_PREFIX}{id}"),
        id: id.to_owned(),
    }
}

fn without_hooks(git: &Git, record_path: &str) -> Git {
    let git = Rc::clone(git);
    let record_path = record_path.to_owned();
    Rc::new(move |cwd, args| {
        let mut full = vec!["-c".to_owned(), format!("core.hooksPath={record_path}")];
        full.extend(args.iter().cloned());
        git(cwd, &full)
    })
}

fn save_record(file: &str, run: &Value) -> CoreResult<()> {
    let pending = format!("{file}.tmp");
    let result = (|| -> CoreResult<()> {
        let text = format!("{}\n", stringify(run, 2));
        write_new_file(&pending, &text)?;
        std::fs::rename(&pending, file).map_err(|error| fs_error(&error, "rename", file))
    })();
    let cleanup = remove_file_force(&pending);
    match cleanup {
        Ok(()) => result,
        Err(error) => Err(error),
    }
}

fn remove_run_tree(git: &Git, root: &str, path: &str) -> CoreResult<()> {
    let status = git(
        path,
        &[
            "status".into(),
            "--porcelain".into(),
            "--untracked-files=all".into(),
            "--ignored".into(),
            "--ignore-submodules=none".into(),
        ],
    )?;
    if !status.is_empty() {
        return Err(offing_error(
            "invalid-argument",
            "Autopilot cannot remove a worktree with local changes.",
        ));
    }
    git(root, &["worktree".into(), "remove".into(), path.into()])?;
    Ok(())
}

fn delete_run_branch(git: &Git, root: &str, branch: &str, base_commit: &str) -> CoreResult<()> {
    let reference = format!("refs/heads/{branch}");
    let registered = git(
        root,
        &[
            "worktree".into(),
            "list".into(),
            "--porcelain".into(),
            "-z".into(),
        ],
    )?;
    if registered
        .split('\0')
        .any(|field| field == format!("branch {reference}"))
    {
        return Err(offing_error(
            "invalid-argument",
            format!("Autopilot left the checked-out branch {branch} intact."),
        ));
    }
    if git(
        root,
        &[
            "update-ref".into(),
            "-d".into(),
            reference,
            base_commit.into(),
        ],
    )
    .is_err()
    {
        return Err(offing_error(
            "invalid-argument",
            format!("Autopilot could not remove {branch} at its recorded commit."),
        ));
    }
    Ok(())
}

fn make_checkout(location: &RunLocation, git: &Git) -> AutopilotCheckout {
    let tree = location.tree.clone();
    let git = Rc::clone(git);
    let call: GitCall = Rc::new(move |args| git(&tree, args));
    AutopilotCheckout {
        evidence_directory: location.directory.clone(),
        git: call,
    }
}

/// The default scope only admits exact, tracked test files. No command runs to discover them.
pub fn tracked_autopilot_test_files(root: &str) -> CoreResult<Vec<String>> {
    tracked_autopilot_test_files_with(&DeferredWorktreeBackend, root)
}

pub fn tracked_autopilot_test_files_with(
    backend: &dyn WorktreeBackend,
    root: &str,
) -> CoreResult<Vec<String>> {
    let git = restricted_git(&backend.git_runner());
    let files = git(root, &["ls-files".into(), "-z".into()])?;
    let directory_pattern = Regex::new(r"(?:^|/)(?:tests?|__tests__|spec)/").unwrap();
    let file_pattern =
        Regex::new(r"(?:^|/)(?:test_[^/]+|[^/]+[._-](?:test|spec))\.[^./]+$").unwrap();
    Ok(files
        .split('\0')
        .filter(|path| directory_pattern.is_match(path) || file_pattern.is_match(path))
        .map(str::to_owned)
        .collect())
}

/// ```typescript
/// withAutopilotWorktree(path, run, prepare)
/// ```
pub fn with_autopilot_worktree<F>(
    path: &str,
    run: &mut Value,
    prepare: F,
) -> CoreResult<RunLocation>
where
    F: FnOnce(&str, &AutopilotCheckout, &mut Value) -> CoreResult<()>,
{
    with_autopilot_worktree_with(path, run, &DeferredWorktreeBackend, prepare)
}

pub fn with_autopilot_worktree_with<F>(
    path: &str,
    run: &mut Value,
    backend: &dyn WorktreeBackend,
    prepare: F,
) -> CoreResult<RunLocation>
where
    F: FnOnce(&str, &AutopilotCheckout, &mut Value) -> CoreResult<()>,
{
    let local_git = restricted_git(&backend.git_runner());
    let root = repository_root(&local_git, path)?;
    let inspect_git = without_filters(&local_git, &root)?;
    let status = inspect_git(
        &root,
        &[
            "status".into(),
            "--porcelain".into(),
            "--untracked-files=all".into(),
            "--ignore-submodules=none".into(),
        ],
    )?;
    if !status.is_empty() {
        return Err(dirty_tree_error());
    }
    let base_commit = js_trim(
        &inspect_git(
            &root,
            &[
                "rev-parse".into(),
                "--verify".into(),
                "HEAD^{commit}".into(),
            ],
        )
        .unwrap_or_default(),
    )
    .to_owned();
    if base_commit.is_empty() {
        return Err(offing_error(
            "invalid-argument",
            "Autopilot requires a committed Git HEAD.",
        ));
    }
    let directory = mkdtemp(PREFIX)?;
    let basename = Path::new(&directory)
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default();
    let id = basename
        .strip_prefix(PREFIX)
        .map(str::to_owned)
        .unwrap_or_else(|| basename.clone());
    let location = run_location(&directory, &id);
    let git = without_hooks(&inspect_git, &location.record);
    let branch_created = Cell::new(false);
    let tree_created = Cell::new(false);
    let outcome = (|| -> CoreResult<()> {
        git(
            &root,
            &[
                "branch".into(),
                location.branch.clone(),
                base_commit.clone(),
            ],
        )?;
        branch_created.set(true);
        git(
            &root,
            &[
                "worktree".into(),
                "add".into(),
                "--quiet".into(),
                location.tree.clone(),
                location.branch.clone(),
            ],
        )?;
        tree_created.set(true);
        let object = run
            .as_object_mut()
            .ok_or_else(|| JsError::type_error("autopilot run must be an object"))?;
        object.insert(
            "checkout".into(),
            json!({
                "id": location.id,
                "branch": location.branch,
                "baseCommit": base_commit,
            }),
        );
        let checkout = make_checkout(&location, &git);
        prepare(&location.tree, &checkout, run)?;
        save_record(&location.record, run)?;
        Ok(())
    })();
    match outcome {
        Ok(()) => Ok(location),
        Err(error) => {
            let cleanup = (|| -> CoreResult<()> {
                if tree_created.get() {
                    remove_run_tree(&git, &root, &location.tree)?;
                }
                if branch_created.get() {
                    delete_run_branch(&git, &root, &location.branch, &base_commit)?;
                }
                std::fs::remove_dir(&directory)
                    .map_err(|error| fs_error(&error, "rmdir", &directory))?;
                Ok(())
            })();
            if cleanup.is_err() {
                Err(offing_error(
                    "invalid-argument",
                    format!(
                        "Preparation stopped. Review {} and {} before cleanup.",
                        location.branch, location.directory
                    ),
                ))
            } else {
                Err(error)
            }
        }
    }
}

fn is_commit_text(value: &str) -> bool {
    let bytes = value.as_bytes();
    (bytes.len() == 40 || bytes.len() == 64)
        && bytes
            .iter()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(byte))
}

fn invalid_run_record() -> JsError {
    JsError::error("Invalid run record.")
}

fn read_base_commit(location: &RunLocation) -> CoreResult<String> {
    let directory = std::fs::symlink_metadata(&location.directory)
        .map_err(|error| fs_error(&error, "lstat", &location.directory))?;
    if !directory.file_type().is_dir() {
        return Err(invalid_run_record());
    }
    let record_meta = std::fs::symlink_metadata(&location.record)
        .map_err(|error| fs_error(&error, "lstat", &location.record))?;
    if !record_meta.file_type().is_file() {
        return Err(invalid_run_record());
    }
    let raw = read_json_file(&location.record, 1024.0 * 1024.0).map_err(to_js_error)?;
    let Some(raw_object) = record(&raw) else {
        return Err(invalid_run_record());
    };
    let checkout = raw_object.get("checkout").and_then(record);
    let Some(checkout) = checkout else {
        return Err(invalid_run_record());
    };
    if raw_object.get("schemaVersion").and_then(Value::as_str) != Some("offing.autopilot-run.v1")
        || raw_object.get("mode").and_then(Value::as_str) != Some("prepare")
        || checkout.get("id").and_then(Value::as_str) != Some(location.id.as_str())
        || checkout.get("branch").and_then(Value::as_str) != Some(location.branch.as_str())
    {
        return Err(invalid_run_record());
    }
    let Some(base_commit) = checkout
        .get("baseCommit")
        .and_then(Value::as_str)
        .filter(|value| is_commit_text(value))
    else {
        return Err(invalid_run_record());
    };
    Ok(base_commit.to_owned())
}

fn normalized_path(path: &str) -> PathBuf {
    let mut output = PathBuf::new();
    for component in Path::new(path).components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                output.pop();
            }
            Component::RootDir | Component::Prefix(_) | Component::Normal(_) => {
                output.push(component.as_os_str());
            }
        }
    }
    output
}

fn same_lexical_path(left: &str, right: &str) -> bool {
    let left = normalized_path(left).to_string_lossy().into_owned();
    let right = normalized_path(right).to_string_lossy().into_owned();
    #[cfg(windows)]
    {
        left.eq_ignore_ascii_case(&right)
    }
    #[cfg(not(windows))]
    {
        left == right
    }
}

fn registered_trees(git: &Git, root: &str, temporary: &str) -> CoreResult<Vec<RunLocation>> {
    let output = git(
        root,
        &[
            "worktree".into(),
            "list".into(),
            "--porcelain".into(),
            "-z".into(),
        ],
    )?;
    let needle = format!("branch refs/heads/{BRANCH_PREFIX}");
    let mut locations = Vec::new();
    for entry in output.split("\0\0") {
        let fields: Vec<&str> = entry.split('\0').collect();
        let Some(reference) = fields.iter().find(|field| field.starts_with(&needle)) else {
            continue;
        };
        let id = &reference[needle.len()..];
        if !is_run_id(id) {
            continue;
        }
        let location = run_location(&js_join(&[temporary, &format!("{PREFIX}{id}")]), id);
        let Some(tree_field) = fields.first() else {
            continue;
        };
        let Some(tree) = tree_field.strip_prefix("worktree ") else {
            continue;
        };
        if !same_lexical_path(tree, &location.tree) {
            continue;
        }
        locations.push(location);
    }
    Ok(locations)
}

fn find_run(path: &str, id: Option<&str>, backend: &dyn WorktreeBackend) -> CoreResult<FoundRun> {
    let local_git = restricted_git(&backend.git_runner());
    let root = repository_root(&local_git, path)?;
    let inspect_git = without_filters(&local_git, &root)?;
    let temporary = real_tmpdir()?;
    let trees = registered_trees(&inspect_git, &root, &temporary)?;
    let location = if id.is_none() && trees.len() == 1 {
        Some(trees[0].clone())
    } else {
        trees
            .iter()
            .find(|tree| id.is_some_and(|wanted| wanted == tree.id))
            .cloned()
    };
    let Some(location) = location else {
        let detail = if trees.len() > 1 && id.is_none() {
            let ids: Vec<String> = trees.iter().map(|tree| tree.id.clone()).collect();
            format!(" Choose a run ID: {}.", ids.join(", "))
        } else {
            String::new()
        };
        return Err(offing_error(
            "invalid-argument",
            format!("No unique prepared Autopilot worktree found.{detail}"),
        ));
    };
    let git = without_hooks(&inspect_git, &location.record);
    Ok(FoundRun {
        root,
        location,
        git,
    })
}

/// Finds a prepared worktree without running deferred commands.
pub fn find_run_with(
    path: &str,
    id: Option<&str>,
    backend: &dyn WorktreeBackend,
) -> CoreResult<FoundRun> {
    find_run(path, id, backend)
}

/// ```typescript
/// scanLoopCheckout(tree: string): Promise<ScanResult>
/// ```
pub fn scan_loop_checkout(tree: &str) -> CoreResult<ScanResult> {
    scan_loop_checkout_with(&DeferredWorktreeBackend, tree)
}

pub fn scan_loop_checkout_with(
    backend: &dyn WorktreeBackend,
    tree: &str,
) -> CoreResult<ScanResult> {
    let scan = backend.scan_with_builtins(tree, true)?;
    identify_scan(&scan)
}

fn scan_recorded_base(
    git: &Git,
    root: &str,
    base: &str,
    backend: &dyn WorktreeBackend,
) -> CoreResult<ScanResult> {
    let folder = mkdtemp("offing-autopilot-base-")?;
    let tree = js_join(&[&folder, "checkout"]);
    let added = Cell::new(false);
    let result = (|| -> CoreResult<ScanResult> {
        git(
            root,
            &[
                "worktree".into(),
                "add".into(),
                "--quiet".into(),
                "--detach".into(),
                tree.clone(),
                base.to_owned(),
            ],
        )?;
        added.set(true);
        scan_loop_checkout_with(backend, &tree)
    })();
    let cleanup = (|| -> CoreResult<()> {
        if added.get() {
            git(root, &["worktree".into(), "remove".into(), tree.clone()])?;
        }
        std::fs::remove_dir(&folder).map_err(|error| fs_error(&error, "rmdir", &folder))?;
        Ok(())
    })();
    match cleanup {
        Ok(()) => result,
        Err(error) => Err(error),
    }
}

/// ```typescript
/// resumeAutopilotWorktree(path, id, resume)
/// ```
pub fn resume_autopilot_worktree<F>(path: &str, id: &str, resume: F) -> CoreResult<ResumeOutcome>
where
    F: FnOnce(&str, &AutopilotCheckout, &mut Value, &ScanResult) -> CoreResult<()>,
{
    resume_autopilot_worktree_with(path, id, &DeferredWorktreeBackend, resume)
}

pub fn resume_autopilot_worktree_with<F>(
    path: &str,
    id: &str,
    backend: &dyn WorktreeBackend,
    resume: F,
) -> CoreResult<ResumeOutcome>
where
    F: FnOnce(&str, &AutopilotCheckout, &mut Value, &ScanResult) -> CoreResult<()>,
{
    let found = find_run(path, Some(id), backend)?;
    let tree_is_directory = std::fs::symlink_metadata(&found.location.tree)
        .map(|meta| meta.file_type().is_dir())
        .unwrap_or(false);
    let has_base = read_base_commit(&found.location)
        .ok()
        .filter(|base| !base.is_empty())
        .is_some();
    if !tree_is_directory || !has_base {
        return Err(offing_error(
            "invalid-argument",
            "Invalid Autopilot run record.",
        ));
    }
    let lock = js_join(&[&found.location.directory, "resume.lock"]);
    if write_new_file(&lock, "").is_err() {
        return Err(offing_error(
            "invalid-argument",
            "This Autopilot run already has a resume lock.",
        ));
    }
    let result = (|| -> CoreResult<(RunLocation, Value)> {
        let raw = read_json_file(&found.location.record, 1024.0 * 1024.0).map_err(to_js_error)?;
        let mut run = checked_autopilot_run(&raw)?;
        let terminal = run.get("state").and_then(Value::as_str) == Some("stopped")
            && run.get("stopReason").and_then(Value::as_str) == Some("recording-exhausted")
            && run.get("replay").is_some_and(Value::is_object)
            && run.get("checkout").is_some_and(Value::is_object);
        if !terminal {
            return Err(offing_error(
                "invalid-argument",
                "Resume requires a replay stopped at the end of its recording.",
            ));
        }
        let checkout = make_checkout(&found.location, &found.git);
        let branch = run
            .get("checkout")
            .and_then(|value| value.get("branch"))
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_owned();
        let base = run
            .get("checkout")
            .and_then(|value| value.get("baseCommit"))
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_owned();
        let head = run
            .get("replay")
            .and_then(|value| value.get("head"))
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_owned();
        check_replay_checkout(&checkout, &branch, &head, &base)?;
        let before = scan_recorded_base(&found.git, &found.root, &base, backend)?;
        resume(&found.location.tree, &checkout, &mut run, &before)?;
        save_record(&found.location.record, &run)?;
        Ok((found.location.clone(), run))
    })();
    std::fs::remove_file(&lock).map_err(|error| fs_error(&error, "unlink", &lock))?;
    let (location, run) = result?;
    Ok(ResumeOutcome { location, run })
}

/// ```typescript
/// checkReplayCheckout(checkout, branch, head, base)
/// ```
pub fn check_replay_checkout(
    checkout: &AutopilotCheckout,
    branch: &str,
    head: &str,
    base: &str,
) -> CoreResult<()> {
    let accepted = || {
        offing_error(
            "invalid-argument",
            "Autopilot can resume only its unchanged recorded worktree and branch.",
        )
    };
    let symbolic = checkout
        .call_git_str(&["symbolic-ref", "-q", "HEAD"])
        .unwrap_or_default();
    if js_trim(&symbolic) != format!("refs/heads/{branch}") {
        return Err(accepted());
    }
    let rev = checkout.call_git_str(&["rev-parse", "HEAD"])?;
    if js_trim(&rev) != head {
        return Err(accepted());
    }
    if checkout
        .call_git_str(&["merge-base", "--is-ancestor", base, head])
        .is_err()
    {
        return Err(accepted());
    }
    let status = checkout.call_git_str(&[
        "status",
        "--porcelain",
        "--untracked-files=all",
        "--ignored",
        "--ignore-submodules=none",
    ])?;
    if !status.is_empty() {
        return Err(accepted());
    }
    Ok(())
}

/// ```typescript
/// undoAutopilotWorktree(path, id)
/// ```
pub fn undo_autopilot_worktree(path: &str, id: Option<&str>) -> CoreResult<String> {
    undo_autopilot_worktree_with(path, id, &DeferredWorktreeBackend)
}

pub fn undo_autopilot_worktree_with(
    path: &str,
    id: Option<&str>,
    backend: &dyn WorktreeBackend,
) -> CoreResult<String> {
    let found = find_run(path, id, backend)?;
    let entries: Vec<String> = std::fs::read_dir(&found.location.directory)
        .map(|entries| {
            entries
                .filter_map(Result::ok)
                .map(|entry| entry.file_name().to_string_lossy().into_owned())
                .collect()
        })
        .unwrap_or_default();
    if entries
        .iter()
        .any(|name| name != "checkout" && name != RECORD_NAME)
    {
        return Err(offing_error(
            "invalid-argument",
            "Autopilot preserved the checkout and its recorded migration evidence.",
        ));
    }
    let base_commit = read_base_commit(&found.location)
        .ok()
        .filter(|base| !base.is_empty());
    let tree_is_directory = std::fs::symlink_metadata(&found.location.tree)
        .map(|meta| meta.file_type().is_dir())
        .unwrap_or(false);
    let Some(base_commit) = base_commit.filter(|_| tree_is_directory) else {
        return Err(offing_error(
            "invalid-argument",
            "Autopilot cannot undo a missing or advanced prepared run.",
        ));
    };
    let symbolic = (found.git)(
        &found.location.tree,
        &["symbolic-ref".into(), "-q".into(), "HEAD".into()],
    )
    .unwrap_or_default();
    if js_trim(&symbolic) != format!("refs/heads/{}", found.location.branch) {
        return Err(offing_error(
            "invalid-argument",
            "Autopilot cannot undo a missing or advanced prepared run.",
        ));
    }
    let head = (found.git)(&found.location.tree, &["rev-parse".into(), "HEAD".into()])?;
    if js_trim(&head) != base_commit {
        return Err(offing_error(
            "invalid-argument",
            "Autopilot cannot undo a missing or advanced prepared run.",
        ));
    }
    remove_run_tree(&found.git, &found.root, &found.location.tree)?;
    delete_run_branch(
        &found.git,
        &found.root,
        &found.location.branch,
        &base_commit,
    )?;
    std::fs::remove_file(&found.location.record)
        .map_err(|error| fs_error(&error, "unlink", &found.location.record))?;
    std::fs::remove_dir(&found.location.directory)
        .map_err(|error| fs_error(&error, "rmdir", &found.location.directory))?;
    Ok(found.location.branch)
}

/// ```typescript
/// recordLoopEvidence(checkout, name, value, redact)
/// ```
pub fn record_loop_evidence(
    checkout: &AutopilotCheckout,
    name: &str,
    value: &Value,
    redact: &dyn Fn(&str) -> String,
) -> CoreResult<()> {
    let redacted = redact_json(value, redact);
    let json = format!("{}\n", stringify(&redacted, 2));
    let path = js_join(&[&checkout.evidence_directory, name]);
    write_new_file(&path, &json)
}

fn commit_staged(
    checkout: &AutopilotCheckout,
    message: &str,
    permits: &dyn Fn(&str) -> bool,
) -> CoreResult<bool> {
    let output =
        checkout.call_git_str(&["diff", "--cached", "--name-only", "--no-renames", "-z"])?;
    let paths: Vec<&str> = output.split('\0').filter(|path| !path.is_empty()).collect();
    if !paths.iter().all(|path| permits(path)) {
        return Err(JsError::error(
            "Autopilot refused staged changes outside its current scope.",
        ));
    }
    if paths.is_empty() {
        return Ok(false);
    }
    let (name, email) = AUTOPILOT_COMMITTER;
    checkout.call_git(&[
        "-c".into(),
        format!("user.name={name}"),
        "-c".into(),
        format!("user.email={email}"),
        "-c".into(),
        "commit.gpgsign=false".into(),
        "commit".into(),
        "--quiet".into(),
        "-m".into(),
        message.to_owned(),
    ])?;
    Ok(true)
}

/// ```typescript
/// commitReplayTurn(checkout, files, number, driver = "replay")
/// ```
pub fn commit_replay_turn(
    checkout: &AutopilotCheckout,
    files: &[String],
    number: f64,
    driver: Option<&str>,
) -> CoreResult<bool> {
    if files.is_empty() {
        return Ok(false);
    }
    let scope: HashSet<&str> = files.iter().map(String::as_str).collect();
    let mut args = vec![
        "--literal-pathspecs".to_owned(),
        "add".to_owned(),
        "--".to_owned(),
    ];
    args.extend(files.iter().cloned());
    checkout.call_git(&args)?;
    let message = format!(
        "chore: {} Autopilot turn {}",
        driver.unwrap_or("replay"),
        js_number(number)
    );
    commit_staged(checkout, &message, &|path| scope.contains(path))
}

pub(crate) fn local_verify_fix(
    before: &ScanResult,
    after: &ScanResult,
) -> CoreResult<FixVerification> {
    let previous: HashSet<&str> = before
        .findings
        .iter()
        .map(|finding| finding.id.as_str())
        .collect();
    let current: HashSet<&str> = after
        .findings
        .iter()
        .map(|finding| finding.id.as_str())
        .collect();
    let resolved: Vec<Finding> = before
        .findings
        .iter()
        .filter(|finding| !current.contains(finding.id.as_str()))
        .cloned()
        .collect();
    let remaining: Vec<Finding> = after
        .findings
        .iter()
        .filter(|finding| previous.contains(finding.id.as_str()))
        .cloned()
        .collect();
    let introduced: Vec<Finding> = after
        .findings
        .iter()
        .filter(|finding| !previous.contains(finding.id.as_str()))
        .cloned()
        .collect();
    let mut seen = HashSet::new();
    let mut commands = Vec::new();
    for finding in resolved.iter().chain(&remaining).chain(&introduced) {
        if let Some(migration) = &finding.migration {
            for command in &migration.verification {
                if seen.insert(command.command.clone()) {
                    commands.push(json!({
                        "command": command.command,
                        "purpose": command.purpose,
                    }));
                }
            }
        }
    }
    Ok(FixVerification {
        resolved,
        remaining,
        introduced,
        commands,
    })
}

pub(crate) fn build_receipt_local(before: &ScanResult, after: &ScanResult) -> CoreResult<Value> {
    build_receipt_with(before, after, None, |before, after| {
        local_verify_fix(before, after)
    })
}

/// ```typescript
/// commitCodemods(checkout, before, selected, permits, privateText, redact)
/// ```
#[allow(clippy::too_many_arguments)]
pub fn commit_codemods(
    checkout: &AutopilotCheckout,
    before: &ScanResult,
    selected: &HashSet<String>,
    permits: &dyn Fn(&str) -> bool,
    private_text: &dyn Fn(&str) -> bool,
    redact: &dyn Fn(&str) -> String,
) -> CoreResult<ScanResult> {
    commit_codemods_with(
        checkout,
        before,
        selected,
        permits,
        private_text,
        redact,
        &DeferredWorktreeBackend,
    )
}

#[allow(clippy::too_many_arguments)]
pub fn commit_codemods_with(
    checkout: &AutopilotCheckout,
    before: &ScanResult,
    selected: &HashSet<String>,
    permits: &dyn Fn(&str) -> bool,
    private_text: &dyn Fn(&str) -> bool,
    redact: &dyn Fn(&str) -> String,
    backend: &dyn WorktreeBackend,
) -> CoreResult<ScanResult> {
    Ok(commit_codemods_outcome(
        checkout,
        before,
        selected,
        permits,
        private_text,
        redact,
        backend,
    )?
    .scan)
}

#[allow(clippy::too_many_arguments)]
pub fn commit_codemods_outcome(
    checkout: &AutopilotCheckout,
    before: &ScanResult,
    selected: &HashSet<String>,
    permits: &dyn Fn(&str) -> bool,
    private_text: &dyn Fn(&str) -> bool,
    redact: &dyn Fn(&str) -> String,
    backend: &dyn WorktreeBackend,
) -> CoreResult<CodemodOutcome> {
    let mut scoped = before.clone();
    scoped
        .findings
        .retain(|finding| selected.contains(&finding.id));
    let report = backend.plan_fix_report(&scoped)?;
    let patches = report.patches;
    if patches.is_empty()
        || !permits_codemod_patches(&patches, |path| permits(path), |text| private_text(text))
    {
        return Ok(CodemodOutcome {
            scan: before.clone(),
            changed: false,
        });
    }
    let patch = js_join(&[&checkout.evidence_directory, "codemods.patch"]);
    let applied = (|| -> CoreResult<()> {
        let text = backend.render_patches(&patches)?;
        write_new_file(&patch, &text)?;
        checkout.call_git_str(&[
            "apply",
            "--check",
            "--index",
            "--whitespace=nowarn",
            "--",
            &patch,
        ])?;
        checkout.call_git_str(&["apply", "--index", "--whitespace=nowarn", "--", &patch])?;
        commit_staged(checkout, "chore: apply Autopilot codemods", permits)?;
        Ok(())
    })();
    let cleanup = remove_file_force(&patch);
    match cleanup {
        Ok(()) => applied?,
        Err(error) => return Err(error),
    }
    let after = scan_loop_checkout_with(backend, &before.root)?;
    let receipt = build_receipt_local(before, &after)?;
    let evidence = build_verify_result(&receipt, before, &after)?;
    record_loop_evidence(checkout, VERIFY_RESULT_ARTIFACT, &evidence, redact)?;
    Ok(CodemodOutcome {
        scan: after,
        changed: true,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::port::autopilot::state::start_run;
    use crate::types::{ScanResultSchemaVersion, SourceLocation};
    use std::process::{Command, Stdio};

    fn git_command(root: &str, args: &[&str]) -> String {
        let output = Command::new("git")
            .args(args)
            .current_dir(root)
            .output()
            .expect("git runs");
        assert!(
            output.status.success(),
            "git {:?} failed: {}",
            args,
            String::from_utf8_lossy(&output.stderr)
        );
        String::from_utf8_lossy(&output.stdout).into_owned()
    }

    fn init_repo() -> (String, String) {
        let directory = mkdtemp("offing-worktree-test-").unwrap();
        let root = js_join(&[&directory, "repo"]);
        std::fs::create_dir_all(&root).unwrap();
        git_command(&root, &["init", "--quiet"]);
        std::fs::write(js_join(&[&root, "README.md"]), "hello\n").unwrap();
        std::fs::create_dir_all(js_join(&[&root, "tests"])).unwrap();
        std::fs::write(js_join(&[&root, "tests", "a.test.js"]), "test\n").unwrap();
        std::fs::write(js_join(&[&root, "test_x.py"]), "test\n").unwrap();
        std::fs::write(js_join(&[&root, "src.js"]), "code\n").unwrap();
        git_command(&root, &["add", "."]);
        git_command(
            &root,
            &[
                "-c",
                "user.name=Fixture",
                "-c",
                "user.email=fixture@example.invalid",
                "-c",
                "commit.gpgsign=false",
                "commit",
                "--quiet",
                "-m",
                "fixture",
            ],
        );
        let head = git_command(&root, &["rev-parse", "HEAD"]).trim().to_owned();
        (root, head)
    }

    struct RealGitBackend {
        runner: Rc<RawGit>,
    }

    impl RealGitBackend {
        fn new() -> Self {
            let runner: Rc<RawGit> = Rc::new(|root, args, _input, env| {
                let mut command = Command::new("git");
                command.args(args);
                command.current_dir(root);
                command.stdin(Stdio::null());
                if let Some(env) = env.and_then(Value::as_object) {
                    command.env_clear();
                    for (key, value) in env {
                        if let Some(text) = value.as_str() {
                            command.env(key, text);
                        }
                    }
                    if let Ok(home) = std::env::var("HOME") {
                        command.env("HOME", home);
                    }
                }
                let output = command
                    .output()
                    .map_err(|error| JsError::error(error.to_string()))?;
                if !output.status.success() {
                    return Err(JsError::error(
                        String::from_utf8_lossy(&output.stderr).trim().to_owned(),
                    ));
                }
                Ok(String::from_utf8_lossy(&output.stdout).into_owned())
            });
            Self { runner }
        }
    }

    impl WorktreeBackend for RealGitBackend {
        fn git_runner(&self) -> Rc<RawGit> {
            Rc::clone(&self.runner)
        }
    }

    fn scan_at(root: &str, id: &str) -> ScanResult {
        ScanResult {
            schema_version: ScanResultSchemaVersion::OffingScanV1,
            root: root.to_owned(),
            scanned_at: "2026-10-01T00:00:00.000Z".into(),
            identity: None,
            image: None,
            policy: None,
            findings: vec![Finding {
                id: id.to_owned(),
                rule_id: "rule".into(),
                detector: "npm".into(),
                title: "Title".into(),
                summary: "summary".into(),
                severity: crate::types::Severity::Medium,
                confidence: crate::types::Confidence::Exact,
                location: SourceLocation {
                    path: "package.json".into(),
                    line: Some(1.0),
                    column: None,
                    json_pointer: None,
                },
                dependency_path: None,
                replacement: None,
                requires: None,
                deadline: None,
                support: None,
                sources: Vec::new(),
                advisory_ids: None,
                usages: None,
                impact: None,
                migration: None,
                effort: None,
                packages: None,
                affected_packages: None,
            }],
            jobs: None,
            unclassified: None,
            diagnostics: Vec::new(),
            selection: None,
            data: None,
            suppressions: None,
            as_of: None,
            coverage: None,
            incompatibilities: None,
        }
    }

    #[test]
    fn tracked_test_files_follow_the_default_scope() {
        let (root, _) = init_repo();
        let backend = RealGitBackend::new();
        let files = tracked_autopilot_test_files_with(&backend, &root).unwrap();
        assert_eq!(files, vec!["test_x.py", "tests/a.test.js"]);
        std::fs::remove_dir_all(Path::new(&root).parent().unwrap()).unwrap();
    }

    #[test]
    fn worktree_prepare_undo_and_record_evidence_round_trip() {
        let (root, head) = init_repo();
        let backend = RealGitBackend::new();
        let mut run = start_run(&json!("prepare")).unwrap();
        let location =
            with_autopilot_worktree_with(&root, &mut run, &backend, |tree, checkout, run| {
                assert!(Path::new(tree).is_dir());
                assert_eq!(run["checkout"]["baseCommit"], head);
                record_loop_evidence(
                    checkout,
                    "sample.json",
                    &json!({"secret": "hidden"}),
                    &|text| text.replace("hidden", "***"),
                )?;
                let evidence = std::fs::read_to_string(js_join(&[
                    &checkout.evidence_directory,
                    "sample.json",
                ]))
                .unwrap();
                assert_eq!(evidence, "{\n  \"secret\": \"***\"\n}\n");
                assert!(
                    record_loop_evidence(checkout, "sample.json", &json!({}), &|text| text
                        .to_owned())
                    .is_err()
                );
                Ok(())
            })
            .unwrap();
        assert!(is_run_id(&location.id));
        assert!(
            git_command(&root, &["branch", "--list", &location.branch])
                .trim()
                .ends_with(&location.branch)
        );
        assert!(Path::new(&location.tree).is_dir());
        assert_eq!(
            git_command(&location.tree, &["rev-parse", "HEAD"]).trim(),
            head
        );
        let record = std::fs::read_to_string(&location.record).unwrap();
        assert!(record.ends_with('\n'));
        assert_eq!(run["checkout"]["branch"], location.branch);

        let branch = undo_autopilot_worktree_with(&root, Some(&location.id), &backend);
        assert!(branch.is_err(), "evidence must preserve the checkout");
        std::fs::remove_file(js_join(&[&location.directory, "sample.json"])).unwrap();
        let branch = undo_autopilot_worktree_with(&root, Some(&location.id), &backend).unwrap();
        assert_eq!(branch, location.branch);
        assert!(!Path::new(&location.tree).exists());
        assert!(!Path::new(&location.record).exists());
        assert!(
            git_command(&root, &["branch", "--list", &location.branch])
                .trim()
                .is_empty()
        );
        std::fs::remove_dir_all(Path::new(&root).parent().unwrap()).unwrap();
    }

    #[test]
    fn worktree_rejects_dirty_trees_and_commits_replay_turns() {
        let (root, _) = init_repo();
        let backend = RealGitBackend::new();
        let mut run = start_run(&json!("prepare")).unwrap();
        let location = with_autopilot_worktree_with(
            &root,
            &mut run,
            &backend,
            |_tree, _checkout, _run| Ok(()),
        )
        .unwrap();
        std::fs::write(js_join(&[&location.tree, "src.js"]), "changed\n").unwrap();
        let committed = commit_replay_turn(
            &make_checkout(&location, &restricted_git(&backend.git_runner())),
            &["src.js".to_owned()],
            1.0,
            Some("replay"),
        )
        .unwrap();
        assert!(committed);
        let subject = git_command(&location.tree, &["log", "-1", "--format=%s"]);
        assert_eq!(subject.trim(), "chore: replay Autopilot turn 1");
        let status = git_command(&location.tree, &["status", "--porcelain"]);
        assert!(status.is_empty());
        let refused = undo_autopilot_worktree_with(&root, Some(&location.id), &backend);
        assert!(refused.is_err());
        git_command(&location.tree, &["reset", "--hard", "HEAD~1"]);
        undo_autopilot_worktree_with(&root, Some(&location.id), &backend).unwrap();
        std::fs::remove_dir_all(Path::new(&root).parent().unwrap()).unwrap();

        let (root, _) = init_repo();
        std::fs::write(js_join(&[&root, "dirty.txt"]), "dirty\n").unwrap();
        let mut run = start_run(&json!("prepare")).unwrap();
        let error = with_autopilot_worktree_with(
            &root,
            &mut run,
            &backend,
            |_tree, _checkout, _run| Ok(()),
        )
        .unwrap_err();
        assert_eq!(error.code.as_deref(), Some("invalid-argument"));
        assert!(error.message.contains("clean working tree"));
        std::fs::remove_dir_all(Path::new(&root).parent().unwrap()).unwrap();
    }

    #[test]
    fn invalid_records_and_resume_locks_are_rejected() {
        let (root, _) = init_repo();
        let backend = RealGitBackend::new();
        let mut run = start_run(&json!("prepare")).unwrap();
        let location = with_autopilot_worktree_with(
            &root,
            &mut run,
            &backend,
            |_tree, _checkout, _run| Ok(()),
        )
        .unwrap();
        std::fs::write(&location.record, "{}").unwrap();
        let error =
            resume_autopilot_worktree_with(&root, &location.id, &backend, |_, _, _, _| Ok(()))
                .unwrap_err();
        assert_eq!(error.code.as_deref(), Some("invalid-argument"));
        assert!(error.message.contains("Invalid Autopilot run record."));
        let record = stringify(&run, 2);
        std::fs::write(&location.record, format!("{record}\n")).unwrap();
        let lock = js_join(&[&location.directory, "resume.lock"]);
        std::fs::write(&lock, "").unwrap();
        let error =
            resume_autopilot_worktree_with(&root, &location.id, &backend, |_, _, _, _| Ok(()))
                .unwrap_err();
        assert_eq!(
            error.message,
            "This Autopilot run already has a resume lock."
        );
        std::fs::remove_file(&lock).unwrap();
        let error =
            resume_autopilot_worktree_with(&root, &location.id, &backend, |_, _, _, _| Ok(()))
                .unwrap_err();
        assert_eq!(
            error.message,
            "Resume requires a replay stopped at the end of its recording."
        );
        undo_autopilot_worktree_with(&root, Some(&location.id), &backend)
            .or_else(|_| {
                std::fs::remove_file(&location.record).unwrap();
                undo_autopilot_worktree_with(&root, Some(&location.id), &backend)
            })
            .ok();
        // Ensure the fixture cleans up.
        if Path::new(&location.tree).exists() {
            git_command(&root, &["worktree", "remove", "--force", &location.tree]);
        }
        let _ = std::fs::remove_dir_all(Path::new(&root).parent().unwrap());
    }

    #[test]
    fn scan_at_helper_only_demonstrates_the_scan_shape() {
        let scan = scan_at("/repo", "f1");
        assert_eq!(scan.findings.len(), 1);
    }
}
