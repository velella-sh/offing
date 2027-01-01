//! Port of `src/runtime-upgrade-pr.ts`.

use serde_json::Value;

use crate::port::actions_rescue::{
    CheckoutPublication, RescueAccess, RescueRuntime, rescue_checkout_with,
};
use crate::port::required::{CoreResult, JsError};
use crate::types::ScanResult;

fn deferred_plan(_result: &ScanResult, _runtime: &str, _day: &str) -> CoreResult<Value> {
    Err(JsError::error(
        "deferred: src/fix/runtime-upgrade.ts planRuntimeUpgrade is not wired yet",
    ))
}

/// The date a scan is judged on: its `asOf`, or the day of `scannedAt`.
pub fn upgrade_day(result: &ScanResult) -> String {
    result
        .as_of
        .clone()
        .unwrap_or_else(|| result.scanned_at.chars().take(10).collect())
}

/// `plan(result)` from the baseline: plans the one runtime upgrade for a scan.
pub fn upgrade_checkout_plan(
    result: &ScanResult,
    runtime: &str,
    planner: &dyn Fn(&ScanResult, &str, &str) -> CoreResult<Value>,
) -> CoreResult<Value> {
    planner(result, runtime, &upgrade_day(result))
}

fn publication<'a>(
    runtime: &'a str,
    planner: &'a dyn Fn(&ScanResult, &str, &str) -> CoreResult<Value>,
) -> CheckoutPublication<'a> {
    CheckoutPublication {
        branch: format!("offing/runtime-{runtime}"),
        title: format!("Offing: upgrade the {runtime} runtime"),
        detectors: None,
        plan: Box::new(move |result, _source| upgrade_checkout_plan(result, runtime, planner)),
    }
}

/// ```typescript
/// upgradeCheckout(root: string, repository: string, runtime: UpgradeRuntime, access: RescueAccess): Promise<RescueOutcome>
/// ```
pub fn upgrade_checkout(
    root: &str,
    repository: &str,
    runtime: &str,
    access: &RescueAccess,
) -> CoreResult<Value> {
    let publication = publication(runtime, &deferred_plan);
    rescue_checkout_with(
        root,
        repository,
        access,
        &publication,
        &RescueRuntime::default(),
    )
}

/// Opens or updates the upgrade pull request with the runtime planner supplied by the caller.
pub fn upgrade_checkout_with(
    root: &str,
    repository: &str,
    runtime: &str,
    access: &RescueAccess,
    planner: &dyn Fn(&ScanResult, &str, &str) -> CoreResult<Value>,
    rescue: &RescueRuntime,
) -> CoreResult<Value> {
    let publication = publication(runtime, planner);
    rescue_checkout_with(root, repository, access, &publication, rescue)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::port::actions_rescue::{
        FixPullRequestTarget, ProcessGit, RepositoryScanner, RescueHost, support_temp_directory,
    };
    use crate::types::ScanResult;
    use serde_json::json;
    use std::process::Command;
    use std::sync::Mutex;
    use url::Url;

    struct TempRepository {
        root: String,
    }

    impl Drop for TempRepository {
        fn drop(&mut self) {
            if let Some(parent) = std::path::Path::new(&self.root).parent() {
                let _ = std::fs::remove_dir_all(parent);
            }
        }
    }

    fn run_git(cwd: &str, args: &[&str]) {
        let status = Command::new("git")
            .current_dir(cwd)
            .args(args)
            .status()
            .expect("run git");
        assert!(status.success(), "git {args:?} failed");
    }

    fn repository() -> TempRepository {
        let directory = support_temp_directory("offing-runtime-pr-").unwrap();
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
        std::fs::write(format!("{root}/.nvmrc"), "18\n").unwrap();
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
        TempRepository { root }
    }

    fn scan_result(root: &str, as_of: Option<&str>, scanned_at: &str) -> ScanResult {
        serde_json::from_value(json!({
            "schemaVersion": "offing.scan.v1",
            "root": root,
            "scannedAt": scanned_at,
            "asOf": as_of,
            "findings": [],
            "diagnostics": []
        }))
        .unwrap()
    }

    struct MockScanner {
        scan: ScanResult,
    }

    impl RepositoryScanner for MockScanner {
        fn scan(&self, _root: &str, _detectors: Option<&[String]>) -> CoreResult<ScanResult> {
            Ok(self.scan.clone())
        }
    }

    struct MockHost {
        target: Mutex<Option<FixPullRequestTarget>>,
    }

    impl RescueHost for MockHost {
        fn default_branch(&self, _target: &FixPullRequestTarget) -> CoreResult<Option<String>> {
            Ok(Some("main".into()))
        }

        fn publish_fix_pull_request(
            &self,
            _result: &ScanResult,
            target: &FixPullRequestTarget,
        ) -> CoreResult<Value> {
            *self.target.lock().unwrap() = Some(target.clone());
            Ok(json!({"status": "opened", "fixes": 1, "number": 1}))
        }
    }

    #[test]
    fn upgrade_checkout_uses_the_runtime_branch_title_and_plan_day() {
        let repo = repository();
        let host = MockHost {
            target: Mutex::new(None),
        };
        let scanner = MockScanner {
            scan: scan_result(&repo.root, Some("2026-01-15"), "2026-01-01T12:00:00.000Z"),
        };
        let rescue = RescueRuntime {
            git: &ProcessGit,
            host: &host,
            scanner: &scanner,
        };
        let called = Mutex::new(Vec::<(String, String, String)>::new());
        let planner = |result: &ScanResult, runtime: &str, day: &str| -> CoreResult<Value> {
            called
                .lock()
                .unwrap()
                .push((result.root.clone(), runtime.to_owned(), day.to_owned()));
            Ok(json!({
                "runtime": runtime,
                "patches": [],
                "refusals": [{
                    "fixer": "runtime-upgrade",
                    "findingId": "runtime-upgrade:.nvmrc:1",
                    "ruleId": "runtime-upgrade.node",
                    "path": ".nvmrc",
                    "line": 1,
                    "reason": "held"
                }]
            }))
        };
        let outcome = upgrade_checkout_with(
            &repo.root,
            "o/r",
            "node",
            &RescueAccess {
                token: "t".into(),
                api_url: None,
                origin: None,
            },
            &planner,
            &rescue,
        )
        .unwrap();
        assert_eq!(outcome["repository"], "o/r");
        assert_eq!(outcome["refusals"][0]["path"], ".nvmrc");
        assert_eq!(
            called.lock().unwrap().as_slice(),
            &[(
                repo.root.clone(),
                "node".to_string(),
                "2026-01-15".to_string()
            )]
        );
        let target = host.target.lock().unwrap().clone().unwrap();
        assert_eq!(target.branch, "offing/runtime-node");
        assert_eq!(target.title, "Offing: upgrade the node runtime");
        assert_eq!(target.detectors, None);
        assert_eq!(target.base_branch, "main");
    }

    #[test]
    fn missing_as_of_uses_the_scanned_at_day_prefix() {
        let result = scan_result("/repo", None, "2026-02-03T04:05:06.000Z");
        assert_eq!(upgrade_day(&result), "2026-02-03");
        let as_of = scan_result("/repo", Some("2025-12-31"), "2026-02-03T00:00:00Z");
        assert_eq!(upgrade_day(&as_of), "2025-12-31");
        let planner = |_result: &ScanResult, runtime: &str, day: &str| -> CoreResult<Value> {
            Ok(json!({"runtime": runtime, "day": day, "patches": [], "refusals": []}))
        };
        let plan = upgrade_checkout_plan(&result, "python", &planner).unwrap();
        assert_eq!(plan["runtime"], "python");
        assert_eq!(plan["day"], "2026-02-03");
    }
}
