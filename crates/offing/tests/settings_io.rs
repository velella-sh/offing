use offing::port::{agent_drivers, config, init_hooks, init_personal, mcp, offing_error, why_red};
use serde_json::{Value, json};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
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
            "offing-settings-{prefix}-{}-{id}-{nanos}",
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

    fn join(&self, name: &str) -> PathBuf {
        self.path.join(name)
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

fn git(root: &Path, args: &[&str]) -> bool {
    Command::new("git")
        .args(args)
        .current_dir(root)
        .status()
        .is_ok_and(|status| status.success())
}

fn env_with(overrides: &[(&str, &str)]) -> Value {
    let mut map = serde_json::Map::new();
    for (key, value) in std::env::vars() {
        map.insert(key, Value::String(value));
    }
    for (key, value) in overrides {
        map.insert((*key).into(), Value::String((*value).into()));
    }
    Value::Object(map)
}

fn command_env(command: &mut Command, env: &Value) {
    command.env_clear();
    if let Some(object) = env.as_object() {
        for (key, value) in object {
            if let Some(value) = value.as_str() {
                command.env(key, value);
            }
        }
    }
}

fn severity(value: &str) -> offing::types::Severity {
    serde_json::from_value(Value::String(value.into())).unwrap()
}

#[test]
fn init_hooks_creates_updates_and_refuses_foreign_hooks() {
    let root = TempDir::new("hooks");
    assert!(git(root.path(), &["init", "-q"]));
    let options = init_hooks::InitHooksOptions {
        root: root.string(),
        gate: severity("high"),
        dry_run: false,
    };
    let created = init_hooks::init_hooks(&options).unwrap();
    assert_eq!(created.change, "created");
    assert_eq!(created.file, ".git/hooks/pre-push");
    assert!(created.written);
    assert!(created.manager.is_none());
    assert!(created.snippet.is_none());
    let hook_path = root.join(".git/hooks/pre-push");
    let text = fs::read_to_string(&hook_path).unwrap();
    assert!(text.starts_with("#!/bin/sh\n"));
    assert!(text.contains("--fail-on high"));
    assert!(text.contains(init_hooks::HOOK_BEGIN));
    assert!(text.contains(init_hooks::HOOK_END));
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = fs::metadata(&hook_path).unwrap().permissions().mode();
        assert_ne!(mode & 0o111, 0);
    }

    let unchanged = init_hooks::init_hooks(&options).unwrap();
    assert_eq!(unchanged.change, "unchanged");
    assert!(!unchanged.written);
    assert!(unchanged.diff.is_empty());
    assert_eq!(fs::read_to_string(&hook_path).unwrap(), text);

    let updated = init_hooks::init_hooks(&init_hooks::InitHooksOptions {
        root: root.string(),
        gate: severity("medium"),
        dry_run: false,
    })
    .unwrap();
    assert_eq!(updated.change, "updated");
    assert!(updated.written);
    let new_text = fs::read_to_string(&hook_path).unwrap();
    assert!(new_text.contains("--fail-on medium"));
    assert!(!new_text.contains("--fail-on high"));
    assert_eq!(new_text.matches(init_hooks::HOOK_BEGIN).count(), 1);

    let dry_root = TempDir::new("hooks-dry");
    assert!(git(dry_root.path(), &["init", "-q"]));
    let dry = init_hooks::init_hooks(&init_hooks::InitHooksOptions {
        root: dry_root.string(),
        gate: severity("high"),
        dry_run: true,
    })
    .unwrap();
    assert_eq!(dry.change, "created");
    assert!(!dry.written);
    assert!(dry.diff.contains("offing scan"));
    assert!(!dry_root.join(".git/hooks/pre-push").exists());

    let foreign = TempDir::new("hooks-foreign");
    assert!(git(foreign.path(), &["init", "-q"]));
    fs::create_dir_all(foreign.join(".git/hooks")).unwrap();
    let foreign_path = foreign.join(".git/hooks/pre-push");
    fs::write(&foreign_path, "#!/bin/sh\necho mine\n").unwrap();
    let error = init_hooks::init_hooks(&init_hooks::InitHooksOptions {
        root: foreign.string(),
        gate: severity("high"),
        dry_run: false,
    })
    .unwrap_err();
    assert_eq!(error.name, "AgentFileError");
    assert_eq!(error.code.as_deref(), Some("invalid-agent-file"));
    assert!(error.message.contains("not managed by Offing"));
    assert_eq!(
        fs::read_to_string(&foreign_path).unwrap(),
        "#!/bin/sh\necho mine\n"
    );

    let not_dir = TempDir::new("hooks-file");
    let file = not_dir.join("file.txt");
    fs::write(&file, "x").unwrap();
    let error = init_hooks::init_hooks(&init_hooks::InitHooksOptions {
        root: file.to_string_lossy().into_owned(),
        gate: severity("high"),
        dry_run: false,
    })
    .unwrap_err();
    assert_eq!(error.name, "AgentFileError");
    assert!(error.message.contains("is not a directory."));

    let outside = TempDir::new("hooks-no-git");
    let error = init_hooks::init_hooks(&init_hooks::InitHooksOptions {
        root: outside.string(),
        gate: severity("high"),
        dry_run: false,
    })
    .unwrap_err();
    assert_eq!(error.name, "AgentFileError");
    assert!(error.message.contains("not inside a Git repository"));
}

#[test]
fn init_hooks_leaves_hook_managers_alone() {
    let husky = TempDir::new("hooks-husky");
    assert!(git(husky.path(), &["init", "-q"]));
    fs::create_dir_all(husky.join(".husky")).unwrap();
    fs::write(husky.join(".husky/pre-commit"), "npm test\n").unwrap();
    let result = init_hooks::init_hooks(&init_hooks::InitHooksOptions {
        root: husky.string(),
        gate: severity("high"),
        dry_run: false,
    })
    .unwrap();
    assert_eq!(result.change, "managed");
    assert_eq!(result.file, ".husky/pre-push");
    assert!(!result.written);
    assert_eq!(result.manager.as_deref(), Some("husky"));
    assert_eq!(
        result.snippet.as_deref(),
        Some("npx --no-install offing scan . --fail-on high --format compact")
    );
    assert!(!husky.join(".git/hooks/pre-push").exists());

    for name in [
        "lefthook.yml",
        "lefthook.yaml",
        ".lefthook.yml",
        ".lefthook.yaml",
    ] {
        let root = TempDir::new("hooks-lefthook");
        assert!(git(root.path(), &["init", "-q"]));
        fs::write(root.join(name), "pre-commit:\n").unwrap();
        let result = init_hooks::init_hooks(&init_hooks::InitHooksOptions {
            root: root.string(),
            gate: severity("high"),
            dry_run: false,
        })
        .unwrap();
        assert_eq!(result.change, "managed");
        assert_eq!(result.file, name);
        assert_eq!(result.manager.as_deref(), Some("lefthook"));
        assert!(result.snippet.as_deref().unwrap().contains("pre-push:\n"));
    }
}

#[test]
fn init_hooks_detected_hosts_inspect_markers_and_path_binaries() {
    let root = TempDir::new("hooks-detect-root");
    let home = TempDir::new("hooks-detect-home");
    let bin = TempDir::new("hooks-detect-bin");
    let marker = root.join(".codex");
    fs::create_dir_all(&marker).unwrap();
    let executable = bin.join("claude");
    fs::write(&executable, "#!/bin/sh\n").unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&executable, fs::Permissions::from_mode(0o755)).unwrap();
    }
    let non_executable = bin.join("gemini");
    fs::write(&non_executable, "not executable").unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&non_executable, fs::Permissions::from_mode(0o644)).unwrap();
    }
    let env = json!({
        "PATH": bin.string(),
        "CODEX_HOME": "",
        "CLAUDE_CONFIG_DIR": home.join(".claude-custom").to_string_lossy(),
    });
    let hosts = vec![
        json!({ "id": "codex", "markers": [".codex"], "binaries": [], "adapter": { "id": "codex" } }),
        json!({ "id": "claude", "markers": [], "binaries": ["claude"], "adapter": { "id": "claude-code" } }),
        json!({ "id": "gemini", "markers": [], "binaries": ["gemini"], "adapter": { "id": "gemini" } }),
        json!({ "id": "claude-home", "markers": [], "binaries": [], "adapter": { "id": "claude-code" } }),
    ];
    fs::create_dir_all(home.join(".claude-custom")).unwrap();
    let detected =
        init_hooks::detected_hook_hosts(&hosts, &root.string(), Some(&env), Some(&home.string()));
    let ids: Vec<&str> = detected
        .iter()
        .filter_map(|host| host.get("id").and_then(Value::as_str))
        .collect();
    assert_eq!(ids, vec!["codex", "claude", "claude-home"]);
}

#[test]
fn init_personal_dry_run_decline_write_update_and_refusals() {
    let home = TempDir::new("personal-home");
    let xdg = home.join(".config");
    let env = env_with(&[
        ("HOME", &home.string()),
        ("USERPROFILE", &home.string()),
        ("XDG_CONFIG_HOME", &xdg.to_string_lossy()),
        (
            "GIT_CONFIG_GLOBAL",
            &home.join(".gitconfig").to_string_lossy(),
        ),
        ("GIT_CONFIG_NOSYSTEM", "1"),
    ]);
    let hooks = xdg.join("offing").join("git-hooks");
    let config_file = xdg.join("offing").join("config.json");
    let options = init_personal::InitPersonalOptions {
        gate: severity("high"),
        dry_run: true,
        env: Some(env.clone()),
    };
    let dry = init_personal::init_personal(&options, None).unwrap();
    assert_eq!(dry.change, "created");
    assert!(!dry.written);
    assert!(dry.diff.contains("--fail-on high"));
    assert!(!config_file.exists());
    assert!(!hooks.join("pre-push").exists());

    let declined = init_personal::init_personal(
        &init_personal::InitPersonalOptions {
            gate: severity("high"),
            dry_run: false,
            env: Some(env.clone()),
        },
        Some(&|_| false),
    )
    .unwrap();
    assert_eq!(declined.change, "declined");
    assert!(!declined.written);
    assert!(!config_file.exists());

    let yes = |_: &str| true;
    let created = init_personal::init_personal(
        &init_personal::InitPersonalOptions {
            gate: severity("medium"),
            dry_run: false,
            env: Some(env.clone()),
        },
        Some(&yes),
    )
    .unwrap();
    assert_eq!(created.change, "created");
    assert!(created.written);
    assert_eq!(
        fs::read_to_string(&config_file).unwrap(),
        "{\n  \"failOn\": \"medium\"\n}\n"
    );
    let hook_text = fs::read_to_string(hooks.join("pre-push")).unwrap();
    assert!(hook_text.contains("--fail-on medium"));
    assert!(hook_text.contains("offing_input=$(cat)"));
    assert!(init_personal::has_personal_config(Some(&env)).unwrap());
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        assert_ne!(
            fs::metadata(hooks.join("pre-push"))
                .unwrap()
                .permissions()
                .mode()
                & 0o111,
            0
        );
    }
    let mut git = Command::new("git");
    git.args(["config", "--global", "--get", "core.hooksPath"]);
    command_env(&mut git, &env);
    let output = git.output().unwrap();
    assert_eq!(
        String::from_utf8_lossy(&output.stdout).trim(),
        hooks.to_string_lossy()
    );

    let unchanged = init_personal::init_personal(
        &init_personal::InitPersonalOptions {
            gate: severity("medium"),
            dry_run: false,
            env: Some(env.clone()),
        },
        Some(&yes),
    )
    .unwrap();
    assert_eq!(unchanged.change, "unchanged");
    assert!(!unchanged.written);
    assert!(unchanged.diff.is_empty());

    let updated = init_personal::init_personal(
        &init_personal::InitPersonalOptions {
            gate: severity("low"),
            dry_run: false,
            env: Some(env.clone()),
        },
        Some(&yes),
    )
    .unwrap();
    assert_eq!(updated.change, "updated");
    assert_eq!(
        fs::read_to_string(&config_file).unwrap(),
        "{\n  \"failOn\": \"low\"\n}\n"
    );

    let unmanaged_home = TempDir::new("personal-unmanaged");
    let unmanaged_xdg = unmanaged_home.join(".config");
    let unmanaged_env = env_with(&[
        ("HOME", &unmanaged_home.string()),
        ("XDG_CONFIG_HOME", &unmanaged_xdg.to_string_lossy()),
        (
            "GIT_CONFIG_GLOBAL",
            &unmanaged_home.join(".gitconfig").to_string_lossy(),
        ),
        ("GIT_CONFIG_NOSYSTEM", "1"),
    ]);
    let unmanaged_hooks = unmanaged_xdg.join("offing").join("git-hooks");
    fs::create_dir_all(&unmanaged_hooks).unwrap();
    fs::write(unmanaged_hooks.join("pre-push"), "#!/bin/sh\necho mine\n").unwrap();
    let error = init_personal::init_personal(
        &init_personal::InitPersonalOptions {
            gate: severity("high"),
            dry_run: false,
            env: Some(unmanaged_env.clone()),
        },
        Some(&yes),
    )
    .unwrap_err();
    assert_eq!(error.name, "AgentFileError");
    assert!(error.message.contains("not managed by Offing"));
    assert!(!unmanaged_xdg.join("offing").join("config.json").exists());

    let other_home = TempDir::new("personal-other-hooks");
    let other_env = env_with(&[
        ("HOME", &other_home.string()),
        (
            "XDG_CONFIG_HOME",
            &other_home.join(".config").to_string_lossy(),
        ),
        (
            "GIT_CONFIG_GLOBAL",
            &other_home.join(".gitconfig").to_string_lossy(),
        ),
        ("GIT_CONFIG_NOSYSTEM", "1"),
    ]);
    let mut git = Command::new("git");
    git.args(["config", "--global", "core.hooksPath", "/somewhere/else"]);
    command_env(&mut git, &other_env);
    assert!(git.status().unwrap().success());
    let error = init_personal::init_personal(
        &init_personal::InitPersonalOptions {
            gate: severity("high"),
            dry_run: false,
            env: Some(other_env),
        },
        Some(&yes),
    )
    .unwrap_err();
    assert_eq!(error.name, "AgentFileError");
    assert!(error.message.contains("already uses /somewhere/else"));
}

#[test]
fn init_personal_hook_chains_to_the_repository_hook() {
    let home = TempDir::new("personal-chain");
    let env = env_with(&[
        ("HOME", &home.string()),
        ("USERPROFILE", &home.string()),
        ("XDG_CONFIG_HOME", &home.join(".config").to_string_lossy()),
        (
            "GIT_CONFIG_GLOBAL",
            &home.join(".gitconfig").to_string_lossy(),
        ),
        ("GIT_CONFIG_NOSYSTEM", "1"),
    ]);
    let yes = |_: &str| true;
    init_personal::init_personal(
        &init_personal::InitPersonalOptions {
            gate: severity("high"),
            dry_run: false,
            env: Some(env.clone()),
        },
        Some(&yes),
    )
    .unwrap();
    #[cfg(unix)]
    {
        let repo = home.join("repo");
        let remote = home.join("remote.git");
        fs::create_dir_all(&repo).unwrap();
        let mut init_remote = Command::new("git");
        init_remote.args(["init", "-q", "--bare", remote.to_string_lossy().as_ref()]);
        command_env(&mut init_remote, &env);
        assert!(init_remote.status().unwrap().success());
        let mut init_repo = Command::new("git");
        init_repo
            .args(["init", "-q", "-b", "main"])
            .current_dir(&repo);
        command_env(&mut init_repo, &env);
        assert!(init_repo.status().unwrap().success());
        let marker = home.join("repo-hook-ran");
        let repo_hook = repo.join(".git/hooks/pre-push");
        fs::write(
            &repo_hook,
            format!("#!/bin/sh\ntouch {}\n", marker.display()),
        )
        .unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&repo_hook, fs::Permissions::from_mode(0o755)).unwrap();
        }
        let mut commit = Command::new("git");
        commit
            .args([
                "-c",
                "user.name=t",
                "-c",
                "user.email=t@t",
                "commit",
                "-q",
                "--allow-empty",
                "-m",
                "x",
            ])
            .current_dir(&repo);
        command_env(&mut commit, &env);
        assert!(commit.status().unwrap().success());
        let mut push = Command::new("git");
        push.args(["push", remote.to_string_lossy().as_ref(), "main"])
            .current_dir(&repo)
            .env("OFFING_SKIP", "1");
        command_env(&mut push, &env);
        push.env("OFFING_SKIP", "1");
        let output = push.output().unwrap();
        assert!(
            output.status.success(),
            "{}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(marker.exists(), "the repository's own pre-push hook ran");
    }
}

#[test]
fn config_find_and_load_search_upward_and_resolve_baselines() {
    let root = TempDir::new("config-root");
    let sub = root.join("packages/app");
    fs::create_dir_all(&sub).unwrap();
    fs::write(
        root.join(".offing.json"),
        json!({ "failOn": "high", "baseline": ["baselines/current.json"] }).to_string(),
    )
    .unwrap();
    let found = config::find_config_file(&sub.to_string_lossy()).unwrap();
    assert_eq!(found, root.join(".offing.json").to_string_lossy());
    let loaded = config::load_config(Some(&sub.to_string_lossy()))
        .unwrap()
        .unwrap();
    let expected = json!({
        "failOn": "high",
        "baseline": [root.join("baselines").join("current.json").to_string_lossy()],
        "configPath": root.join(".offing.json").to_string_lossy(),
    });
    assert_eq!(loaded, expected);

    let direct = config::load_config(Some(&root.join(".offing.json").to_string_lossy()))
        .unwrap()
        .unwrap();
    assert_eq!(direct, expected);
    let other_file = root.join("README.md");
    fs::write(&other_file, "x").unwrap();
    assert_eq!(
        config::load_config(Some(&other_file.to_string_lossy()))
            .unwrap()
            .unwrap(),
        expected
    );
    assert_eq!(
        config::load_config(Some(&root.join("missing").to_string_lossy())).unwrap(),
        None
    );

    let repo = TempDir::new("config-git-root");
    fs::create_dir_all(repo.join(".git")).unwrap();
    fs::create_dir_all(repo.join("child")).unwrap();
    fs::write(root.join(".offing.json"), "{}").unwrap();
    assert_eq!(
        config::find_config_file(&repo.join("child").to_string_lossy()),
        None
    );
    let worktree = TempDir::new("config-worktree-root");
    fs::write(worktree.join(".git"), "gitdir: elsewhere\n").unwrap();
    fs::create_dir_all(worktree.join("child")).unwrap();
    assert_eq!(
        config::find_config_file(&worktree.join("child").to_string_lossy()),
        None
    );
}

#[test]
fn config_load_reports_invalid_json_and_validation_errors() {
    let root = TempDir::new("config-errors");
    let path = root.join(".offing.json");
    fs::write(&path, "{").unwrap();
    let error = config::load_config(Some(&root.string())).unwrap_err();
    assert_eq!(error.name, "ConfigError");
    assert_eq!(error.code.as_deref(), Some("invalid-config"));
    assert_eq!(
        error.message,
        format!(
            "Invalid JSON in {}: Expected property name or '}}' in JSON at position 1 (line 1 column 2)",
            path.display()
        )
    );

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::write(&path, "{}").unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o000)).unwrap();
        if let Err(error) = config::load_config(Some(&root.string())) {
            assert_eq!(error.name, "ConfigError");
            assert_eq!(
                error.message,
                format!(
                    "Cannot read config file at {}: EACCES: permission denied, open '{}'",
                    path.display(),
                    path.display()
                )
            );
        }
        fs::set_permissions(&path, fs::Permissions::from_mode(0o644)).unwrap();
    }

    fs::write(&path, json!({ "unknownSetting": "foo" }).to_string()).unwrap();
    let error = config::load_config(Some(&root.string())).unwrap_err();
    assert_eq!(error.name, "ConfigError");
    assert!(error.message.contains("Unknown key in"));
    assert!(error.message.contains("unknownSetting"));

    let missing = TempDir::new("config-missing");
    assert_eq!(config::load_config(Some(&missing.string())).unwrap(), None);
    let file_path = missing.join("x.txt");
    fs::write(&file_path, "x").unwrap();
    assert_eq!(
        config::load_config(Some(&file_path.to_string_lossy())).unwrap(),
        None
    );
}

#[test]
fn why_red_reads_bounded_evidence_files() {
    let root = TempDir::new("why-red");
    let log = root.join("run.log");
    let artifact = "2026-12-28T00:00:00Z ##[error]This request has been automatically failed because it uses a deprecated version of `actions/upload-artifact: v3`.";
    fs::write(&log, artifact).unwrap();
    let files = why_red::read_run_evidence(&[log.to_string_lossy().into_owned()]).unwrap();
    assert_eq!(files.len(), 1);
    assert_eq!(files[0].file, log.to_string_lossy());
    assert_eq!(files[0].contents, artifact);

    let missing =
        why_red::read_run_evidence(&[root.join("absent.log").to_string_lossy().into_owned()])
            .unwrap_err();
    assert_eq!(missing.name, "OffingError");
    assert_eq!(missing.code.as_deref(), Some("invalid-argument"));
    assert!(missing.message.contains("run log"));
    assert!(missing.message.contains("20 MB"));

    let directory = why_red::read_run_evidence(&[root.string()]).unwrap_err();
    assert_eq!(directory.code.as_deref(), Some("invalid-argument"));

    let big = root.join("big.log");
    let file = fs::File::create(&big).unwrap();
    file.set_len(20_000_001).unwrap();
    let oversized = why_red::read_run_evidence(&[big.to_string_lossy().into_owned()]).unwrap_err();
    assert_eq!(oversized.code.as_deref(), Some("invalid-argument"));
}

#[test]
fn agent_result_read_json_refuses_links_directories_and_oversized_files() {
    let root = TempDir::new("read-json");
    let file = root.join("result.json");
    fs::write(&file, "{\"ok\":true}").unwrap();
    let parsed = agent_drivers::result::read_json_file(&file.to_string_lossy(), 100.0).unwrap();
    assert_eq!(parsed, json!({ "ok": true }));

    let oversized =
        agent_drivers::result::read_json_file(&file.to_string_lossy(), 3.0).unwrap_err();
    assert_eq!(oversized.message, "Expected a bounded regular JSON file.");

    let directory = agent_drivers::result::read_json_file(&root.string(), 100.0).unwrap_err();
    assert_eq!(directory.message, "Expected a bounded regular JSON file.");

    let missing =
        agent_drivers::result::read_json_file(&root.join("missing.json").to_string_lossy(), 100.0)
            .unwrap_err();
    assert_eq!(missing.name, "Error");
    assert!(!missing.message.is_empty());

    let invalid = root.join("invalid.json");
    fs::write(&invalid, "{").unwrap();
    let error =
        agent_drivers::result::read_json_file(&invalid.to_string_lossy(), 100.0).unwrap_err();
    assert_eq!(error.name, "SyntaxError");

    let lossy = root.join("lossy.json");
    fs::write(&lossy, b"{\"value\":\"a\xffb\"}").unwrap();
    let parsed = agent_drivers::result::read_json_file(&lossy.to_string_lossy(), 100.0).unwrap();
    assert_eq!(parsed, json!({ "value": "a\u{FFFD}b" }));

    let overflow = root.join("overflow.json");
    fs::write(
        &overflow,
        "{\"schemaVersion\":\"offing.agent-run.v1\",\"status\":\"completed\",\"summary\":\"x\",\"filesTouched\":[\"a\"],\"turns\":1e400,\"usage\":{\"inputTokens\":null,\"outputTokens\":null,\"costUsd\":null},\"driver\":{\"name\":\"x\",\"version\":null}}",
    )
    .unwrap();
    let parsed =
        agent_drivers::result::read_json_file(&overflow.to_string_lossy(), 1000.0).unwrap();
    let error = agent_drivers::result::checked_result(&parsed).unwrap_err();
    assert_eq!(error.message, "Invalid offing.agent-run.v1 result.");

    #[cfg(unix)]
    {
        let long_name = "a".repeat(300);
        let long_path = root.join(&long_name);
        let error =
            agent_drivers::result::read_json_file(&long_path.to_string_lossy(), 100.0).unwrap_err();
        assert_eq!(
            error.message,
            format!(
                "ENAMETOOLONG: name too long, open '{}'",
                long_path.display()
            )
        );
    }

    #[cfg(unix)]
    {
        let target = root.join("target.json");
        fs::write(&target, "{\"target\":true}").unwrap();
        let link = root.join("link.json");
        std::os::unix::fs::symlink(&target, &link).unwrap();
        let error =
            agent_drivers::result::read_json_file(&link.to_string_lossy(), 100.0).unwrap_err();
        assert_eq!(error.name, "Error");
        assert_eq!(error.code.as_deref(), Some("ELOOP"));
        assert_eq!(
            error.message,
            format!(
                "ELOOP: too many symbolic links encountered, open '{}'",
                link.display()
            )
        );

        let fifo = root.join("fifo.json");
        let status = Command::new("mkfifo").arg(&fifo).status().unwrap();
        assert!(status.success());
        let error =
            agent_drivers::result::read_json_file(&fifo.to_string_lossy(), 100.0).unwrap_err();
        assert_eq!(error.message, "Expected a bounded regular JSON file.");
    }
}

#[test]
fn config_load_preserves_nonfinite_values_and_literal_marker_objects() {
    let root = TempDir::new("config-nonfinite");
    let path = root.join(".offing.json");

    fs::write(&path, "{\"\\u0000offing:non-finite\":\"Infinity\"}").unwrap();
    let error = config::load_config(Some(&root.string())).unwrap_err();
    assert_eq!(error.name, "ConfigError");
    assert_eq!(error.code.as_deref(), Some("invalid-config"));
    assert_eq!(
        error.message,
        format!(
            "Unknown key in {}: \"\u{0}offing:non-finite\" (allowed keys: fail-on, ignore, data-version, baseline, policy, extends, autopilot, autoMerge, cooldown, pullRequests, kubeVersion, selfHostedLabels, support, action).",
            path.display()
        )
    );

    fs::write(&path, "{\"failOn\":1e400}").unwrap();
    let error = config::load_config(Some(&root.string())).unwrap_err();
    assert_eq!(
        error.message,
        format!(
            "Invalid severity for fail-on in {}: \"Infinity\" (expected none, info, low, medium, high, critical).",
            path.display()
        )
    );

    fs::write(
        &path,
        "{\"failOn\":{\"\\u0000offing:non-finite\":\"Infinity\"}}",
    )
    .unwrap();
    let error = config::load_config(Some(&root.string())).unwrap_err();
    assert_eq!(
        error.message,
        format!(
            "Invalid severity for fail-on in {}: \"[object Object]\" (expected none, info, low, medium, high, critical).",
            path.display()
        )
    );

    fs::write(&path, "1e400").unwrap();
    let error = config::load_config(Some(&root.string())).unwrap_err();
    assert_eq!(
        error.message,
        format!(
            "Invalid configuration in {}: expected a JSON object.",
            path.display()
        )
    );

    fs::write(&path, "{\"ignore\":\"\\ud83d\"}").unwrap();
    let loaded = config::load_config(Some(&root.string())).unwrap().unwrap();
    let serialized = mcp::limit::serialized(&loaded);
    assert!(serialized.contains("\\ud83d"), "{serialized}");
    assert!(!serialized.contains('\u{FFFD}'), "{serialized}");

    fs::write(&path, "{\"failOn\":{\"toString\":1}}").unwrap();
    let error = config::load_config(Some(&root.string())).unwrap_err();
    assert_eq!(error.name, "TypeError");
    assert_eq!(error.message, "Cannot convert object to primitive value");

    let parsed = offing_error::js_json_parse("{\"failOn\":1e400}").unwrap();
    assert_eq!(
        config::validate_config(&parsed, None).unwrap_err().message,
        "Invalid severity for fail-on in .offing.json: \"Infinity\" (expected none, info, low, medium, high, critical)."
    );
}
