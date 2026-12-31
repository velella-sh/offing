//! Port of `src/upgrade/publish.ts`.

use crate::port::offing_error::{
    PortError, PortResult, js_join, js_number_value, js_truthy, node_fs_error,
};
use serde_json::{Map, Value};

/// The GitHub API target `action-fix-pr` receives. It is part of the deferred boundary.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ApiTarget {
    pub api_url: String,
    pub repository: String,
    pub token: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RemoteBranch {
    pub sha: String,
    pub bot_owned: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct UpsertOutcome {
    pub status: String,
    pub number: Option<f64>,
    pub url: Option<String>,
}

/// The later-wave modules `src/action-fix-pr.ts` and `src/fix/git.ts` are injected at this boundary.
pub trait UpgradeBoundary {
    fn github_request(
        &mut self,
        api: &ApiTarget,
        method: &str,
        path: &str,
        body: Option<&Value>,
    ) -> PortResult<Value>;
    fn find_pull_request(&mut self, api: &ApiTarget, branch: &str) -> PortResult<Option<Value>>;
    fn inspect_remote_branch(
        &mut self,
        root: &str,
        branch: &str,
        title: &str,
    ) -> PortResult<RemoteBranch>;
    fn limit_refusal(
        &mut self,
        api: &ApiTarget,
        root: &str,
        existing: Option<&Value>,
    ) -> PortResult<Option<String>>;
    fn push_branch(&mut self, root: &str, branch: &str, remote: &RemoteBranch) -> PortResult<()>;
    fn upsert_fix_pull_request(
        &mut self,
        api: &ApiTarget,
        base_branch: &str,
        branch: &str,
        body: &str,
        existing: Option<&Value>,
        title: &str,
    ) -> PortResult<UpsertOutcome>;
    fn git(&mut self, root: &str, args: &[String]) -> PortResult<String>;
}

fn field_string(value: &Value, key: &str) -> String {
    value
        .get(key)
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string()
}

/// Writes the planned files. A path that is no longer a regular file is refused.
pub fn write_changes(root: &str, changes: &[Value]) -> PortResult<()> {
    for change in changes {
        let path = change.get("path").and_then(Value::as_str).unwrap_or("");
        let joined = js_join(&[root, path]);
        let info = std::fs::symlink_metadata(&joined)
            .map_err(|error| node_fs_error(&error, "lstat", &joined))?;
        if !info.file_type().is_file() {
            return Err(PortError::offing(
                "invalid-argument",
                format!("{path} is not a regular file."),
            ));
        }
    }
    for change in changes {
        let path = change.get("path").and_then(Value::as_str).unwrap_or("");
        let after = change.get("after").and_then(Value::as_str).unwrap_or("");
        let joined = js_join(&[root, path]);
        std::fs::write(&joined, after.as_bytes())
            .map_err(|error| node_fs_error(&error, "open", &joined))?;
    }
    Ok(())
}

/// Text from the repository inside a code span, so it cannot mention anyone or add markup.
pub fn quoted(text: &str) -> String {
    let mut replaced = String::new();
    let mut in_run = false;
    for character in text.chars() {
        if matches!(character, '`' | '\r' | '\n' | '\t') {
            if !in_run {
                replaced.push(' ');
                in_run = true;
            }
        } else {
            replaced.push(character);
            in_run = false;
        }
    }
    format!("`{}`", replaced.trim())
}

fn render_section(title: &str, items: &[String]) -> Vec<String> {
    if items.is_empty() {
        return Vec::new();
    }
    let mut lines = vec![String::new(), format!("## {title}"), String::new()];
    for item in items {
        lines.push(format!("- {}", quoted(item)));
    }
    lines
}

fn string_list(value: Option<&Value>) -> Vec<String> {
    value
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .map(|item| item.as_str().unwrap_or("").to_string())
                .collect()
        })
        .unwrap_or_default()
}

pub fn render_body(plan: &Value) -> String {
    let name = field_string(plan, "name");
    let version = field_string(plan, "version");
    let changes: Vec<String> = plan
        .get("changes")
        .and_then(Value::as_array)
        .map(|changes| {
            changes
                .iter()
                .map(|change| field_string(change, "path"))
                .collect()
        })
        .unwrap_or_default();
    let refusals = string_list(plan.get("refusals"));
    let warnings = string_list(plan.get("warnings"));
    let mut lines = vec![format!(
        "Upgrades {} to {}, as requested with `offing upgrade`.",
        quoted(&name),
        quoted(&version)
    )];
    if let Some(note) = plan.get("note").and_then(Value::as_str) {
        lines.push(String::new());
        lines.push(quoted(note));
    }
    lines.extend(render_section(
        "Warning: this target has a lifecycle problem",
        &warnings,
    ));
    lines.extend(render_section("Changed files", &changes));
    lines.extend(render_section("Left for you", &refusals));
    lines.push(String::new());
    lines.push(
        "Offing did not run your tests; review the diff and the checks before merging.".into(),
    );
    lines.join("\n")
}

fn default_branch(value: &Value) -> Option<&str> {
    let response = value.as_object()?;
    response.get("default_branch").and_then(Value::as_str)
}

/// The default branch, after checking that the checkout is clean and is exactly its latest commit.
pub fn publishable_base(
    target: &Value,
    api: &ApiTarget,
    boundary: &mut dyn UpgradeBoundary,
) -> PortResult<String> {
    let root = field_string(target, "root");
    let response =
        boundary.github_request(api, "GET", &format!("/repos/{}", api.repository), None)?;
    let Some(base) = default_branch(&response) else {
        return Err(PortError::plain(format!(
            "GitHub named no default branch for {}.",
            api.repository
        )));
    };
    let base = base.to_string();
    let status = boundary.git(
        &root,
        &[
            "status".into(),
            "--porcelain".into(),
            "--untracked-files=all".into(),
        ],
    )?;
    if !status.trim().is_empty() {
        return Err(PortError::offing(
            "invalid-argument",
            "The pull request needs a clean working tree.",
        ));
    }
    let remote = boundary.git(
        &root,
        &[
            "ls-remote".into(),
            "--refs".into(),
            "origin".into(),
            format!("refs/heads/{base}"),
        ],
    )?;
    let remote_head = remote.split('\t').next().unwrap_or("").to_string();
    let head = boundary
        .git(&root, &["rev-parse".into(), "HEAD".into()])?
        .trim()
        .to_string();
    if remote_head != head {
        return Err(PortError::offing(
            "invalid-argument",
            format!("Check out the latest {base} from origin first."),
        ));
    }
    Ok(base)
}

/// Commits on a detached HEAD, so no local branch is created or reset, then restores the checkout.
pub fn commit_and_push<F>(
    target: &Value,
    changes: &[Value],
    message: &str,
    boundary: &mut dyn UpgradeBoundary,
    mut push: F,
) -> PortResult<()>
where
    F: FnMut(&mut dyn UpgradeBoundary, &str) -> PortResult<()>,
{
    let root = field_string(target, "root");
    let identity = target.get("identity").and_then(Value::as_object);
    let head = boundary
        .git(
            &root,
            &["rev-parse".into(), "--abbrev-ref".into(), "HEAD".into()],
        )?
        .trim()
        .to_string();
    let original = if head == "HEAD" {
        boundary
            .git(&root, &["rev-parse".into(), "HEAD".into()])?
            .trim()
            .to_string()
    } else {
        head
    };
    let mut author: Vec<String> = Vec::new();
    if let Some(identity) = identity {
        let name = identity.get("name").and_then(Value::as_str).unwrap_or("");
        let email = identity.get("email").and_then(Value::as_str).unwrap_or("");
        author = vec![
            "-c".into(),
            format!("user.name={name}"),
            "-c".into(),
            format!("user.email={email}"),
            "-c".into(),
            "commit.gpgsign=false".into(),
        ];
    }
    boundary.git(&root, &["checkout".into(), "-q".into(), "--detach".into()])?;
    let inner = (|| -> PortResult<()> {
        write_changes(&root, changes)?;
        let mut add = vec!["add".to_string(), "--".to_string()];
        for change in changes {
            add.push(field_string(change, "path"));
        }
        boundary.git(&root, &add)?;
        let mut commit = author.clone();
        commit.extend([
            "commit".into(),
            "-q".into(),
            "-m".into(),
            message.to_string(),
        ]);
        boundary.git(&root, &commit)?;
        push(boundary, &root)
    })();
    let cleanup = |boundary: &mut dyn UpgradeBoundary| -> PortResult<()> {
        boundary.git(&root, &["reset".into(), "-q".into(), "--hard".into()])?;
        boundary.git(&root, &["checkout".into(), "-q".into(), original.clone()])?;
        Ok(())
    };
    match inner {
        Err(error) => {
            cleanup(boundary)?;
            Err(error)
        }
        Ok(()) => {
            cleanup(boundary)?;
            Ok(())
        }
    }
}

fn slug(value: &str) -> String {
    let mut replaced = String::new();
    let mut replacing = false;
    for character in value.chars() {
        let allowed = character.is_ascii_alphanumeric() || matches!(character, '.' | '_' | '-');
        if allowed {
            replaced.push(character);
            replacing = false;
        } else if !replacing {
            replaced.push('-');
            replacing = true;
        }
    }
    let mut collapsed = String::new();
    for character in replaced.chars() {
        if character == '.' && collapsed.ends_with('.') {
            continue;
        }
        collapsed.push(character);
    }
    collapsed
}

fn branch_slug(value: &str) -> String {
    let lower = value.to_lowercase();
    if lower.ends_with(".lock") {
        value[..value.len() - 5].to_string()
    } else if lower.ends_with('.') {
        value[..value.len() - 1].to_string()
    } else {
        value.to_string()
    }
}

fn api_target(target: &Value) -> ApiTarget {
    let api_url = match target.get("apiUrl") {
        Some(Value::Null) | None => "https://api.github.com".to_string(),
        Some(Value::String(value)) => value.clone(),
        Some(other) => other.to_string(),
    };
    ApiTarget {
        api_url,
        repository: field_string(target, "repository"),
        token: field_string(target, "token"),
    }
}

/// Applies a direct upgrade and publishes it as a ready pull request.
pub fn publish_upgrade(
    plan: &Value,
    target: &Value,
    boundary: &mut dyn UpgradeBoundary,
) -> PortResult<Value> {
    let api = api_target(target);
    let name = field_string(plan, "name");
    let version = field_string(plan, "version");
    let raw_slug = slug(&format!("{name}-{version}"));
    let branch = format!("offing/upgrade/{}", branch_slug(&raw_slug));
    let title = format!("chore: upgrade {name} to {version}");
    let base_branch = publishable_base(target, &api, boundary)?;
    let root = field_string(target, "root");
    let remote = boundary.inspect_remote_branch(&root, &branch, &title)?;
    if !remote.bot_owned {
        let mut result = Map::new();
        result.insert("status".into(), Value::String("protected".into()));
        result.insert("branch".into(), Value::String(branch));
        return Ok(Value::Object(result));
    }
    let existing = boundary.find_pull_request(&api, &branch)?;
    let limit_existing = match &existing {
        Some(value) if value.get("merged_at").is_some_and(js_truthy) => None,
        _ => existing.clone(),
    };
    let reason = boundary.limit_refusal(&api, &root, limit_existing.as_ref())?;
    if let Some(reason) = reason.filter(|reason| !reason.is_empty()) {
        let mut result = Map::new();
        result.insert("status".into(), Value::String("deferred".into()));
        result.insert("branch".into(), Value::String(branch));
        result.insert("reason".into(), Value::String(reason));
        return Ok(Value::Object(result));
    }
    let changes = plan
        .get("changes")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    commit_and_push(target, &changes, &title, boundary, |boundary, root| {
        boundary.push_branch(root, &branch, &remote)
    })?;
    let body = render_body(plan);
    let outcome = boundary.upsert_fix_pull_request(
        &api,
        &base_branch,
        &branch,
        &body,
        existing.as_ref(),
        &title,
    )?;
    let mut result = Map::new();
    result.insert(
        "status".into(),
        Value::String(if outcome.status == "opened" {
            "opened".into()
        } else {
            "updated".into()
        }),
    );
    result.insert("branch".into(), Value::String(branch));
    if let Some(number) = outcome.number {
        result.insert("number".into(), js_number_value(number));
    }
    if let Some(url) = outcome.url.filter(|url| !url.is_empty()) {
        result.insert("url".into(), Value::String(url));
    }
    Ok(Value::Object(result))
}
