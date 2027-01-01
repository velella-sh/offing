//! Port of `src/campaign/host-git.ts`.

use std::path::Path;
use std::process::Command;

use serde_json::{Map, Value};

use crate::port::autopilot::limits::secrets::child_environments;
use crate::port::campaign::document::invalid_campaign;
use crate::port::required::{CoreResult, JsError};

fn process_env() -> Value {
    Value::Object(
        std::env::vars()
            .map(|(key, value)| (key, Value::String(value)))
            .collect(),
    )
}

fn env_vec(map: &Map<String, Value>) -> Vec<(String, String)> {
    map.iter()
        .filter_map(|(key, value)| value.as_str().map(|text| (key.clone(), text.to_owned())))
        .collect()
}

fn base64_encode(bytes: &[u8]) -> String {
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

fn isolated_env(directory: &str) -> Vec<(String, String)> {
    let source = process_env();
    let children = child_environments(&source, "replay", &[]);
    let mut env: Map<String, Value> = children.tests.clone();
    env.insert("GIT_CONFIG_NOSYSTEM".into(), Value::String("1".into()));
    env.insert(
        "GIT_CONFIG_GLOBAL".into(),
        Value::String(
            Path::new(directory)
                .join("unused-global-git-config")
                .to_string_lossy()
                .into_owned(),
        ),
    );
    env.insert("GIT_TERMINAL_PROMPT".into(), Value::String("0".into()));
    env.insert("GIT_NO_REPLACE_OBJECTS".into(), Value::String("1".into()));
    env.insert("GIT_NO_LAZY_FETCH".into(), Value::String("1".into()));
    env_vec(&env)
}

fn git(
    directory: &str,
    hooks: &str,
    args: &[String],
    env: &[(String, String)],
) -> Result<(), JsError> {
    let mut command = Command::new("git");
    let mut full = vec![
        "-c".to_owned(),
        format!("core.hooksPath={hooks}"),
        "-c".to_owned(),
        "credential.helper=".to_owned(),
        "-c".to_owned(),
        "protocol.allow=never".to_owned(),
        "-c".to_owned(),
        "http.followRedirects=false".to_owned(),
    ];
    full.extend(args.iter().cloned());
    command.args(&full);
    command.current_dir(directory);
    command.env_clear();
    for (key, value) in env {
        command.env(key, value);
    }
    let output = command
        .output()
        .map_err(|error| JsError::error(error.to_string()))?;
    if !output.status.success() {
        return Err(JsError::error(
            String::from_utf8_lossy(&output.stderr).into_owned(),
        ));
    }
    Ok(())
}

fn push_authorization(target: &Value) -> Vec<(String, String)> {
    let gitlab = target.get("gitlab").and_then(Value::as_bool) == Some(true);
    let username = if gitlab { "oauth2" } else { "x-access-token" };
    let token = target.get("token").and_then(Value::as_str).unwrap_or("");
    let authorization = base64_encode(format!("{username}:{token}").as_bytes());
    vec![
        ("GIT_CONFIG_COUNT".into(), "1".into()),
        ("GIT_CONFIG_KEY_0".into(), "http.extraHeader".into()),
        (
            "GIT_CONFIG_VALUE_0".into(),
            format!("Authorization: Basic {authorization}"),
        ),
    ]
}

fn resolve_remote(origin: &str, repository: &str) -> String {
    let path = format!("{repository}.git");
    if path.contains("://") {
        return path;
    }
    if let Some(rest) = path.strip_prefix('/')
        && let Some((scheme, after)) = origin.split_once("://")
    {
        let host = after.split('/').next().unwrap_or(after);
        return format!("{scheme}://{host}/{rest}");
    }
    if origin.ends_with('/') {
        format!("{origin}{path}")
    } else {
        format!("{origin}/{path}")
    }
}

/// ```typescript
/// createCampaignBranch(target: HostTarget, checkout: string, base: string, head: string, branch: string): Promise<void>
/// ```
pub fn create_campaign_branch(
    target: &Value,
    checkout: &str,
    base: &str,
    head: &str,
    branch: &str,
) -> CoreResult<()> {
    use std::sync::atomic::{AtomicU64, Ordering};
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let count = COUNTER.fetch_add(1, Ordering::SeqCst);
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_nanos())
        .unwrap_or(0);
    let directory = std::env::temp_dir().join(format!(
        "offing-campaign-push-{}-{count}-{nanos}",
        std::process::id()
    ));
    std::fs::create_dir_all(&directory).map_err(|error| JsError::error(error.to_string()))?;
    let directory_text = directory.to_string_lossy().into_owned();
    let hooks = directory.join("unused-hooks");
    let hooks_text = hooks.to_string_lossy().into_owned();
    let env = isolated_env(&directory_text);
    let result = (|| -> CoreResult<()> {
        let object_format = if head.len() == 64 { "sha256" } else { "sha1" };
        git(
            &directory_text,
            &hooks_text,
            &[
                "init".into(),
                "--bare".into(),
                "--template=".into(),
                format!("--object-format={object_format}"),
            ],
            &env,
        )?;
        git(
            &directory_text,
            &hooks_text,
            &[
                "-c".into(),
                "protocol.file.allow=always".into(),
                "fetch".into(),
                "--no-tags".into(),
                "--no-recurse-submodules".into(),
                "--".into(),
                checkout.to_owned(),
                head.to_owned(),
            ],
            &env,
        )?;
        git(
            &directory_text,
            &hooks_text,
            &[
                "merge-base".into(),
                "--is-ancestor".into(),
                base.to_owned(),
                head.to_owned(),
            ],
            &env,
        )?;
        let origin = target.get("origin").and_then(Value::as_str).unwrap_or("");
        let repository = target.get("repo").and_then(Value::as_str).unwrap_or("");
        let remote = resolve_remote(origin, repository);
        let reference = format!("refs/heads/{branch}");
        let mut push_env = env.clone();
        push_env.extend(push_authorization(target));
        git(
            &directory_text,
            &hooks_text,
            &[
                "-c".into(),
                "protocol.https.allow=always".into(),
                "-c".into(),
                "protocol.http.allow=always".into(),
                "push".into(),
                "--porcelain".into(),
                "--no-verify".into(),
                format!("--force-with-lease={reference}:"),
                "--".into(),
                remote,
                format!("{head}:{reference}"),
            ],
            &push_env,
        )?;
        Ok(())
    })();
    let _ = std::fs::remove_dir_all(&directory);
    if result.is_err() {
        return Err(invalid_campaign(
            "Campaign could not create its branch. Existing refs were preserved.",
        ));
    }
    Ok(())
}
