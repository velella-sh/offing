use std::cell::{Cell, RefCell};
use std::fs;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::{SystemTime, UNIX_EPOCH};

use offing::port::check_dependency::{check_dependency, create_dependency_checker};
use offing::port::cli_args::{cli_option_args, guard_option_count};
use offing::port::fix_hint::{
    fix_hint, fix_hint_lines, fix_hint_lines_value, fix_hint_value, package_fix_command,
    suggested_version, suggested_version_on, with_fix_hints, with_fix_hints_on,
};
use offing::port::guard::{
    GuardOptions, blocks_install, evaluate_guard, guard_command, parse_allow, parse_guard_args,
    parse_npm_install, parse_npm_package, run_guard,
};
use offing::port::guard_parse::{
    GuardRequest, parse_install, parse_install_with_env, parse_install_with_requirement_parser,
    parse_python_package,
};
use offing::port::offing_error::PortError;
use serde_json::{Value, json};

fn strings(values: &[&str]) -> Vec<String> {
    values.iter().map(|value| (*value).to_owned()).collect()
}

struct TempDir {
    path: PathBuf,
}

impl TempDir {
    fn new(prefix: &str) -> Self {
        let unique = format!(
            "{prefix}-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        );
        let path = std::env::temp_dir().join(unique);
        fs::create_dir_all(&path).unwrap();
        Self { path }
    }

    fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

fn packages_from_request(request: &GuardRequest) -> Vec<(String, Option<String>)> {
    request
        .arguments
        .iter()
        .flat_map(|argument| {
            if let Some(requirements) = &argument.requirements {
                requirements.clone()
            } else if let Some(package) = &argument.package {
                vec![package.clone()]
            } else {
                Vec::new()
            }
        })
        .map(|package| (package.purl, package.version))
        .collect()
}

fn specs_from_request(request: &GuardRequest) -> Vec<String> {
    request
        .arguments
        .iter()
        .filter_map(|argument| {
            argument
                .package
                .as_ref()
                .map(|package| package.spec.clone())
        })
        .collect()
}

fn values_from_request(request: &GuardRequest) -> Vec<String> {
    request
        .arguments
        .iter()
        .map(|argument| argument.value.clone())
        .collect()
}

#[test]
fn parses_each_package_manager_and_its_value_flags() {
    let cases = [
        (
            "npm",
            strings(&["i", "--save-dev", "--prefix", "web app"]),
            "request@2.88.2",
            "pkg:npm/request",
            Some("2.88.2"),
        ),
        (
            "pnpm",
            strings(&["--filter", "my-app", "add", "--workspace"]),
            "request@2.88.2",
            "pkg:npm/request",
            Some("2.88.2"),
        ),
        (
            "yarn",
            strings(&["add", "-D", "--mode=skip-build"]),
            "request@2.88.2",
            "pkg:npm/request",
            Some("2.88.2"),
        ),
        (
            "bun",
            strings(&["add", "-D", "--cwd", "web app"]),
            "request@2.88.2",
            "pkg:npm/request",
            Some("2.88.2"),
        ),
        (
            "pip",
            strings(&["install", "--target", "web app"]),
            "NoSe[extra]==1.3.7",
            "pkg:pypi/nose",
            Some("1.3.7"),
        ),
        (
            "uv",
            strings(&["add", "--group", "dev"]),
            "NoSe[extra]==1.3.7; python_version < '0'",
            "pkg:pypi/nose",
            Some("1.3.7"),
        ),
    ];
    for (manager, mut args, spec, purl, version) in cases {
        args.push(spec.to_owned());
        args.extend(strings(&["--debug", "--version", "-h", "--no-cache"]));
        let request = parse_install(manager, &args).unwrap();
        assert_eq!(request.command, manager);
        assert_eq!(
            packages_from_request(&request),
            vec![(purl.to_owned(), version.map(str::to_owned))]
        );
        assert_eq!(
            values_from_request(&request),
            args,
            "{manager} forwards original arguments"
        );
    }
}

#[test]
fn parses_npm_specs_ranges_and_non_registry_arguments() {
    let args = strings(&[
        "install",
        "--save-dev",
        "@scope/pkg@^1.2.3",
        "request@2.88.2",
        "express",
        "./local",
        "https://example.test/x.tgz",
        "alias@npm:other@1.0.0",
    ]);
    let request = parse_npm_install(&args).unwrap();
    assert_eq!(request.command, "npm");
    assert_eq!(values_from_request(&request), args);
    assert_eq!(
        specs_from_request(&request),
        vec![
            "@scope/pkg@^1.2.3".to_owned(),
            "request@2.88.2".to_owned(),
            "express".to_owned()
        ]
    );
    let packages: Vec<Value> = request
        .arguments
        .iter()
        .filter_map(|argument| argument.package.as_ref())
        .map(|package| serde_json::to_value(package).unwrap())
        .collect();
    assert_eq!(
        packages,
        vec![
            json!({
                "purl": "pkg:npm/%40scope/pkg",
                "version": "1.2.3",
                "spec": "@scope/pkg@^1.2.3"
            }),
            json!({
                "purl": "pkg:npm/request",
                "version": "2.88.2",
                "spec": "request@2.88.2"
            }),
            json!({"purl": "pkg:npm/express", "spec": "express"}),
        ]
    );

    assert_eq!(
        serde_json::to_value(parse_npm_package("@scope/pkg").unwrap()).unwrap(),
        json!({"purl": "pkg:npm/%40scope/pkg", "spec": "@scope/pkg"})
    );
    assert_eq!(parse_npm_package("file:../local"), None);
    assert_eq!(parse_npm_package("./local"), None);
    for spec in [
        "",
        "~/local",
        "@pkg",
        "@scope/pkg@",
        "pkg@1.0.0/2",
        "pkg@npm:other@1.0.0",
        "not a name",
    ] {
        assert_eq!(parse_npm_package(spec), None, "{spec}");
    }
    for spec in [
        "pkg@1.0.0;touch pwned",
        "pkg@1.0.0 && whoami",
        "pkg@$(whoami)",
        "pkg@`id`",
        "pkg@'1.0.0'",
        "pkg@\"1.0.0\"",
    ] {
        assert_eq!(parse_npm_package(spec), None, "{spec}");
    }
    let bounded = parse_npm_package("pkg@>=1.0.0 <2.0.0").unwrap();
    assert_eq!(bounded.purl, "pkg:npm/pkg");
    assert_eq!(bounded.version.as_deref(), Some("1.0.0"));
    let or_range = parse_npm_package("pkg@^1.2.3 || ^2.0.0").unwrap();
    assert_eq!(or_range.version.as_deref(), Some("1.2.3"));
    let partial = parse_npm_package("pkg@1.2").unwrap();
    assert_eq!(partial.version.as_deref(), Some("1.2.0"));
    let scoped = parse_npm_package("@scope/pkg@1.2.3").unwrap();
    assert_eq!(scoped.purl, "pkg:npm/%40scope/pkg");
    assert_eq!(scoped.version.as_deref(), Some("1.2.3"));
}

#[test]
fn keeps_value_taking_flags_and_bare_double_dash_positional() {
    for (args, expected_values, expected_specs) in [
        (
            vec!["npm", "install", "-w", "web", "lodash"],
            vec!["install", "-w", "web", "lodash"],
            vec!["lodash"],
        ),
        (
            vec!["npm", "install", "--prefix", "dir", "pkg"],
            vec!["install", "--prefix", "dir", "pkg"],
            vec!["pkg"],
        ),
        (
            vec!["npm", "install", "--tag", "beta", "pkg"],
            vec!["install", "--tag", "beta", "pkg"],
            vec!["pkg"],
        ),
    ] {
        let request = parse_install(args[0], &strings(&args[1..])).unwrap();
        assert_eq!(values_from_request(&request), strings(&expected_values));
        assert_eq!(specs_from_request(&request), strings(&expected_specs));
    }
    let args = strings(&["install", "--", "request@2.88.2"]);
    let request = parse_npm_install(&args).unwrap();
    assert_eq!(values_from_request(&request), args);
    assert_eq!(specs_from_request(&request), strings(&["request@2.88.2"]));

    let unscoped = parse_python_package("Odd_NAME.Extra[dev]>=1").unwrap();
    assert_eq!(unscoped.purl, "pkg:pypi/odd-name-extra");
    assert_eq!(unscoped.version, None);
}

#[test]
fn reads_requirements_files_with_includes_extras_pins_and_hashes() {
    let temp = TempDir::new("offing-guard-requirements");
    let root = temp.path();
    fs::create_dir_all(root.join("nested")).unwrap();
    let requirements = root.join("test requirements.txt");
    fs::write(
        &requirements,
        "# comment\n--index-url https://example.test\n-r \"nested/base.txt\"\nOdd_NAME.Extra[dev]>=1\n",
    )
    .unwrap();
    fs::write(
        root.join("nested/base.txt"),
        "NoSe[extra]==1.3.7 \\\n --hash=sha256:abc # comment\n",
    )
    .unwrap();
    let root_text = root.to_string_lossy().into_owned();
    let requirements_text = requirements.to_string_lossy().into_owned();
    let expected = vec![
        ("pkg:pypi/nose".to_owned(), Some("1.3.7".to_owned())),
        ("pkg:pypi/odd-name-extra".to_owned(), None),
    ];
    let pip = parse_install_with_env(
        "pip",
        &strings(&["install", "-r", &requirements_text]),
        None,
    )
    .unwrap();
    assert_eq!(packages_from_request(&pip), expected);
    let uv_env = parse_install_with_env(
        "uv",
        &strings(&["add", "-r", "test requirements.txt"]),
        Some(&root_text),
    )
    .unwrap();
    assert_eq!(packages_from_request(&uv_env), expected);
    for args in [
        strings(&["add", &format!("--requirements={requirements_text}")]),
        strings(&[
            "add",
            "-r",
            "test requirements.txt",
            "--directory",
            &root_text,
        ]),
        strings(&["--directory", &root_text, "add", "-rtest requirements.txt"]),
        strings(&[
            &format!("--directory={root_text}"),
            "add",
            "-r",
            "test requirements.txt",
        ]),
    ] {
        let request = parse_install_with_env("uv", &args, None).unwrap();
        assert_eq!(packages_from_request(&request), expected);
    }

    let missing = parse_install_with_env(
        "pip",
        &strings(&["install", "-r", &root.join("missing.txt").to_string_lossy()]),
        None,
    )
    .unwrap_err();
    assert_eq!(missing.name, "GuardUsageError");
    assert_eq!(missing.code.as_deref(), Some("invalid-argument"));
    assert!(missing.message.starts_with("Cannot read requirements file"));

    let remote = parse_install_with_env(
        "uv",
        &strings(&["add", "-r", "https://example.test/requirements.txt"]),
        None,
    )
    .unwrap_err();
    assert_eq!(remote.message, "Expected a local requirements file.");
    let empty = parse_install_with_env("pip", &strings(&["install", "-r"]), None).unwrap_err();
    assert_eq!(empty.message, "Expected a local requirements file.");
}

#[test]
fn python_shared_seam_accepts_valid_injected_requirement_answers() {
    let calls = std::cell::RefCell::new(Vec::new());
    let parser = |value: &str| {
        calls.borrow_mut().push(value.to_owned());
        match value {
            "Custom_Name[extra]>=1.2" => Some(("custom-name".to_owned(), ">=1.2".to_owned())),
            "Pinned==2.0.1" => Some(("pinned".to_owned(), "==2.0.1".to_owned())),
            _ => None,
        }
    };
    let request = parse_install_with_requirement_parser(
        "pip",
        &strings(&["install", "Custom_Name[extra]>=1.2", "Pinned==2.0.1"]),
        None,
        &parser,
    )
    .unwrap();
    assert_eq!(
        calls.into_inner(),
        strings(&["Custom_Name[extra]>=1.2", "Pinned==2.0.1"])
    );
    assert_eq!(
        packages_from_request(&request),
        vec![
            ("pkg:pypi/custom-name".to_owned(), None),
            ("pkg:pypi/pinned".to_owned(), Some("2.0.1".to_owned())),
        ]
    );
}

#[test]
fn rejects_unsupported_managers_and_wrong_verbs() {
    let unsupported = parse_install("gem", &strings(&["install", "rails"])).unwrap_err();
    assert_eq!(unsupported.name, "GuardUsageError");
    assert_eq!(unsupported.code.as_deref(), Some("invalid-argument"));
    assert_eq!(
        unsupported.message,
        "Unsupported package manager \"gem\". Use npm, pnpm, yarn, bun, pip, or uv."
    );
    let wrong = parse_install("npm", &strings(&["ci"])).unwrap_err();
    assert_eq!(wrong.name, "GuardUsageError");
    assert_eq!(wrong.message, "Expected `npm install`; got `npm ci`.");
}

fn no_data(purl: &str) -> Value {
    json!({
        "schemaVersion": "offing.check.v1",
        "purl": purl,
        "status": "no-data",
        "findings": [],
        "message": format!("{purl}: Offing has no lifecycle rule for this package.")
    })
}

fn affected_check(
    purl: &str,
    severity: &str,
    title: &str,
    replacement: &str,
    source: &str,
) -> Value {
    let ecosystem = purl
        .strip_prefix("pkg:")
        .and_then(|rest| rest.split('/').next())
        .unwrap_or("npm");
    json!({
        "schemaVersion": "offing.check.v1",
        "purl": purl,
        "status": "affected",
        "severity": severity,
        "findings": [{
            "ruleId": "test.rule",
            "ecosystem": ecosystem,
            "event": "deprecated",
            "severity": severity,
            "title": title,
            "summary": "Use the replacement.",
            "replacement": replacement,
            "affectedVersions": "vers:npm/*",
            "sources": [{"title": "Source", "url": source}]
        }],
        "message": format!("{purl}: {title}.")
    })
}

#[test]
fn guards_options_gates_and_allow_matching() {
    let entry =
        |purl: &str, version: Option<&str>, spec: &str| offing::port::guard_parse::GuardPackage {
            purl: purl.to_owned(),
            version: version.map(str::to_owned),
            spec: spec.to_owned(),
        };
    let medium = affected_check(
        "pkg:npm/example",
        "medium",
        "test package is deprecated",
        "the replacement",
        "https://example.test/source",
    );
    let medium_check = vec![offing::port::guard::GuardCheck {
        package: entry("pkg:npm/example", Some("1.0.0"), "example@1.0.0"),
        check: Some(medium),
        error: None,
    }];
    assert!(blocks_install(
        &affected_check(
            "pkg:npm/a",
            "high",
            "title",
            "replacement",
            "https://example.test/source"
        ),
        None
    ));
    assert!(!blocks_install(
        &affected_check(
            "pkg:npm/a",
            "medium",
            "title",
            "replacement",
            "https://example.test/source"
        ),
        Some("high")
    ));
    assert!(blocks_install(
        &affected_check(
            "pkg:npm/a",
            "medium",
            "title",
            "replacement",
            "https://example.test/source"
        ),
        Some("medium")
    ));
    assert!(!blocks_install(
        &affected_check(
            "pkg:npm/a",
            "critical",
            "title",
            "replacement",
            "https://example.test/source"
        ),
        Some("none")
    ));

    let options = |fail_on: Option<&str>| GuardOptions {
        fail_on: fail_on.map(str::to_owned),
        ..Default::default()
    };
    assert!(evaluate_guard(&medium_check, &options(Some("high"))).allowed);
    assert!(!evaluate_guard(&medium_check, &options(Some("medium"))).allowed);
    assert!(evaluate_guard(&medium_check, &options(Some("none"))).allowed);
    assert!(
        evaluate_guard(
            &[offing::port::guard::GuardCheck {
                package: entry("pkg:npm/example", Some("1.0.0"), "example@1.0.0"),
                check: None,
                error: Some("boom".to_owned()),
            }],
            &options(Some("none")),
        )
        .blockers
        .len()
            == 1
    );
    let overriding = GuardOptions {
        override_: true,
        ..Default::default()
    };
    assert!(evaluate_guard(&medium_check, &overriding).allowed);

    let parsed = parse_guard_args(&strings(&[
        "--data-version",
        "2026.10.01",
        "--fail-on",
        "high",
        "npm",
        "install",
        "express",
    ]))
    .unwrap();
    assert_eq!(
        values_from_request(&parsed.request),
        strings(&["install", "express"])
    );
    assert_eq!(specs_from_request(&parsed.request), strings(&["express"]));
    assert_eq!(parsed.fail_on.as_deref(), Some("high"));

    assert_eq!(
        parse_allow(Some("pkg:npm/request@2.88.2")).unwrap(),
        "pkg:npm/request@2.88.2"
    );
    assert_eq!(
        parse_allow(Some("pkg:npm/request")).unwrap(),
        "pkg:npm/request"
    );
    for bad in [
        &strings(&["--allow", "request", "npm", "install", "request"])[..],
        &strings(&[
            "--allow",
            "pkg:npm/request?x=y",
            "npm",
            "install",
            "request",
        ])[..],
    ] {
        assert!(
            parse_guard_args(bad)
                .unwrap_err()
                .message
                .contains("--allow needs a package URL")
        );
    }
    let unknown =
        parse_guard_args(&strings(&["--bogus", "npm", "install", "request"])).unwrap_err();
    assert!(unknown.message.starts_with("Unknown guard option"));
    let bad_gate = parse_guard_args(&strings(&[
        "--fail-on",
        "urgent",
        "npm",
        "install",
        "request",
    ]))
    .unwrap_err();
    assert!(bad_gate.message.starts_with("--fail-on needs one of"));
    let missing = parse_guard_args(&[]).unwrap_err();
    assert!(missing.message.starts_with("Missing package manager"));
}

#[test]
fn guard_commands_report_refusals_allow_force_and_errors() {
    let seen_specs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let captured: Rc<RefCell<Option<GuardRequest>>> = Rc::new(RefCell::new(None));
    let seen_specs_clone = seen_specs.clone();
    let captured_clone = captured.clone();
    let result = guard_command(
        &strings(&[
            "npm",
            "install",
            "--save-dev",
            "express@4.18.0",
            "left-pad@1.3.0",
        ]),
        GuardOptions {
            check: Some(Box::new(move |entry| {
                seen_specs_clone.borrow_mut().push(entry.spec.clone());
                Ok(no_data(&entry.purl))
            })),
            run: Some(Box::new(move |request| {
                *captured_clone.borrow_mut() = Some(request.clone());
                Ok(7)
            })),
            ..Default::default()
        },
    )
    .unwrap();
    assert!(result.allowed);
    assert_eq!(result.exit_code, 7);
    assert_eq!(
        result.output,
        "no data for pkg:npm/express@4.18.0, no data for pkg:npm/left-pad@1.3.0"
    );
    assert_eq!(
        *seen_specs.borrow(),
        strings(&["express@4.18.0", "left-pad@1.3.0"])
    );
    let request = captured.borrow().clone().unwrap();
    assert_eq!(request.command, "npm");
    assert_eq!(
        values_from_request(&request),
        strings(&["install", "--save-dev", "express@4.18.0", "left-pad@1.3.0"])
    );
    assert_eq!(
        specs_from_request(&request),
        strings(&["express@4.18.0", "left-pad@1.3.0"])
    );

    let checked = Rc::new(Cell::new(false));
    let checked_clone = checked.clone();
    let result = guard_command(
        &strings(&["npm", "install"]),
        GuardOptions {
            check: Some(Box::new(move |_| {
                checked_clone.set(true);
                Ok(no_data("pkg:npm/unused"))
            })),
            run: Some(Box::new(|_| Ok(3))),
            ..Default::default()
        },
    )
    .unwrap();
    assert!(result.allowed);
    assert_eq!(result.exit_code, 3);
    assert!(!checked.get());

    let check_request = |entry: &offing::port::guard_parse::GuardPackage| {
        Ok(match entry.version.as_deref() {
            Some("2.88.2") => affected_check(
                &entry.purl,
                "high",
                "request is deprecated",
                "Native fetch or a maintained HTTP client",
                "https://www.npmjs.com/package/request",
            ),
            _ => no_data(&entry.purl),
        })
    };
    let blocked = guard_command(
        &strings(&["npm", "install", "request@2.88.2"]),
        GuardOptions {
            check: Some(Box::new(check_request)),
            ..Default::default()
        },
    )
    .unwrap();
    assert!(!blocked.allowed);
    assert_eq!(blocked.exit_code, 1);
    assert_eq!(blocked.blockers.len(), 1);
    assert!(blocked.output.contains("refused to run"));
    assert!(blocked.output.contains("request is deprecated"));
    assert!(
        blocked
            .output
            .contains("Replacement: Native fetch or a maintained HTTP client")
    );
    assert!(
        blocked
            .output
            .contains("Evidence: https://www.npmjs.com/package/request")
    );
    assert!(blocked.output.contains("--force before npm"));

    let lower_bound = guard_command(
        &strings(&["npm", "install", "request@^2.88.2"]),
        GuardOptions {
            check: Some(Box::new(|entry| {
                Ok(affected_check(
                    &entry.purl,
                    "high",
                    "request is deprecated",
                    "Native fetch or a maintained HTTP client",
                    "https://www.npmjs.com/package/request",
                ))
            })),
            ..Default::default()
        },
    )
    .unwrap();
    assert!(!lower_bound.allowed);
    assert!(lower_bound.output.contains("pkg:npm/request@2.88.2"));

    let multiple = |entry: &offing::port::guard_parse::GuardPackage| {
        Ok(affected_check(
            &entry.purl,
            "high",
            "request is deprecated",
            "Native fetch or a maintained HTTP client",
            "https://www.npmjs.com/package/request",
        ))
    };
    let compact = guard_command(
        &strings(&["npm", "install", "request@2.88.2", "request@2.88.1"]),
        GuardOptions {
            check: Some(Box::new(multiple)),
            run: Some(Box::new(|_| Ok(0))),
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!(compact.exit_code, 1);
    assert_eq!(
        compact.output,
        [
            "offing guard: refused to run npm (2 blocked, --fail-on high).",
            "pkg:npm/request@2.88.2 — request is deprecated",
            "Replacement: Native fetch or a maintained HTTP client",
            "Evidence: https://www.npmjs.com/package/request",
            "Use --allow <purl> or --force before npm to override, or --verbose for details.",
        ]
        .join("\n")
    );
    assert_eq!(compact.output.split('\n').count(), 5);

    let verbose = guard_command(
        &strings(&[
            "--verbose",
            "npm",
            "install",
            "request@2.88.2",
            "request@2.88.1",
        ]),
        GuardOptions {
            check: Some(Box::new(multiple)),
            run: Some(Box::new(|_| Ok(0))),
            ..Default::default()
        },
    )
    .unwrap();
    assert!(verbose.output.split('\n').count() > 5);
    assert!(verbose.output.contains("pkg:npm/request@2.88.1"));

    let allowed_version = guard_command(
        &strings(&[
            "--allow",
            "pkg:npm/request@2.88.2",
            "npm",
            "install",
            "request@2.88.2",
            "request@2.88.1",
        ]),
        GuardOptions {
            check: Some(Box::new(multiple)),
            run: Some(Box::new(|_| Ok(0))),
            ..Default::default()
        },
    )
    .unwrap();
    assert!(!allowed_version.allowed);
    assert!(allowed_version.output.contains("pkg:npm/request@2.88.1"));

    let allowed_any = guard_command(
        &strings(&[
            "--allow",
            "pkg:npm/request",
            "npm",
            "install",
            "request@2.88.2",
            "request@2.88.1",
        ]),
        GuardOptions {
            check: Some(Box::new(multiple)),
            run: Some(Box::new(|_| Ok(0))),
            ..Default::default()
        },
    )
    .unwrap();
    assert!(allowed_any.allowed);
    assert!(
        allowed_any
            .output
            .contains("override used for pkg:npm/request@2.88.1")
    );

    let forced = guard_command(
        &strings(&[
            "--fail-on",
            "high",
            "--force",
            "npm",
            "install",
            "request@2.88.2",
        ]),
        GuardOptions {
            check: Some(Box::new(multiple)),
            run: Some(Box::new(|_| Ok(0))),
            ..Default::default()
        },
    )
    .unwrap();
    assert!(forced.allowed);
    assert_eq!(forced.blockers.len(), 1);
    assert!(forced.output.contains("--force was given"));
    assert!(forced.output.contains("Replacement: Native fetch"));

    let forwarded_force = guard_command(
        &strings(&["npm", "install", "--force", "request@2.88.2"]),
        GuardOptions {
            check: Some(Box::new(multiple)),
            ..Default::default()
        },
    )
    .unwrap();
    assert!(!forwarded_force.allowed);
    assert!(!forwarded_force.output.contains("because --force was given"));

    let failure = guard_command(
        &strings(&["npm", "install", "request@2.88.2"]),
        GuardOptions {
            check: Some(Box::new(|_| Err(PortError::plain("rules unavailable")))),
            ..Default::default()
        },
    )
    .unwrap();
    assert!(!failure.allowed);
    assert!(
        failure
            .output
            .contains("could not check (rules unavailable)")
    );

    let report_seen: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let report_seen_clone = report_seen.clone();
    let reported = run_guard(
        &parse_install("npm", &strings(&["install", "request@2.88.2"])).unwrap(),
        GuardOptions {
            check: Some(Box::new(multiple)),
            report: Some(Box::new(move |text| {
                report_seen_clone.borrow_mut().push(text.to_owned());
            })),
            ..Default::default()
        },
    )
    .unwrap();
    assert!(!reported.allowed);
    assert_eq!(
        report_seen.borrow().as_slice(),
        std::slice::from_ref(&reported.output)
    );
}

#[test]
fn guard_gate_thresholds_and_force_before_manager() {
    let check = |entry: &offing::port::guard_parse::GuardPackage| {
        Ok(affected_check(
            &entry.purl,
            "high",
            "request is deprecated",
            "Native fetch or a maintained HTTP client",
            "https://www.npmjs.com/package/request",
        ))
    };
    let ran = Rc::new(Cell::new(0));
    let ran_clone = ran.clone();
    let permissive = guard_command(
        &strings(&["--fail-on", "critical", "npm", "install", "request@2.88.2"]),
        GuardOptions {
            check: Some(Box::new(check)),
            run: Some(Box::new(move |_| {
                ran_clone.set(ran_clone.get() + 1);
                Ok(0)
            })),
            ..Default::default()
        },
    )
    .unwrap();
    assert!(permissive.allowed);
    assert_eq!(ran.get(), 1);

    let parsed =
        parse_guard_args(&strings(&["npm", "install", "--force", "request@2.88.2"])).unwrap();
    assert!(!parsed.override_);
    assert_eq!(
        values_from_request(&parsed.request),
        strings(&["install", "--force", "request@2.88.2"])
    );
    assert_eq!(
        specs_from_request(&parsed.request),
        strings(&["request@2.88.2"])
    );
}

fn rule(id: &str, purl: &str, vers: &str, severity: &str) -> Value {
    let ecosystem = purl
        .strip_prefix("pkg:")
        .and_then(|rest| rest.split('/').next())
        .unwrap_or("npm");
    json!({
        "id": id,
        "ecosystem": ecosystem,
        "purl": purl,
        "vers": vers,
        "event": "deprecated",
        "title": format!("Title {id}"),
        "summary": format!("Summary {id}."),
        "severity": severity,
        "sources": [{"title": "Source", "url": "https://example.com/source"}],
        "provenance": {
            "observedAt": "2026-10-16",
            "reviewedAt": "2026-10-16",
            "reviewer": "test",
            "method": "manual"
        }
    })
}

#[test]
fn dependency_checks_use_synthetic_rules_offline() {
    let deprecated = vec![rule(
        "npm.request.deprecated",
        "pkg:npm/request",
        "vers:npm/*",
        "high",
    )];
    let checker = create_dependency_checker(&deprecated);
    for input in [json!("pkg:npm/request"), json!("pkg:npm/request@2.88.2")] {
        let check = checker(&input).unwrap();
        assert_eq!(check["status"], "affected");
        assert_eq!(check["purl"], "pkg:npm/request");
        assert_eq!(check["schemaVersion"], "offing.check.v1");
        assert_eq!(check["findings"][0]["ruleId"], "npm.request.deprecated");
        assert_eq!(check["findings"][0]["severity"], "high");
        assert_eq!(check["findings"][0]["affectedVersions"], "vers:npm/*");
        assert_eq!(
            check["findings"][0]["sources"][0]["url"],
            "https://example.com/source"
        );
        assert!(check.get("data").is_none());
        assert_eq!(check["severity"], "high");
    }
    let versioned = checker(&json!({"purl": "pkg:npm/request", "version": "2.88.2"})).unwrap();
    assert_eq!(versioned["version"], "2.88.2");
    assert_eq!(
        versioned["message"],
        "pkg:npm/request@2.88.2: Title npm.request.deprecated. Summary npm.request.deprecated."
    );
    let mut extra_rule = rule(
        "npm.request.replaced",
        "pkg:npm/replaced",
        "vers:npm/*",
        "medium",
    );
    extra_rule["replacement"] = json!("pug");
    extra_rule["deadline"] = json!("2026-01-01");
    let extra = create_dependency_checker(&[extra_rule])(&json!("pkg:npm/replaced")).unwrap();
    assert_eq!(extra["findings"][0]["replacement"], "pug");
    assert_eq!(extra["findings"][0]["deadline"], "2026-01-01");
    assert_eq!(
        extra["message"],
        "pkg:npm/replaced: Title npm.request.replaced. Summary npm.request.replaced. Replacement: pug."
    );

    let ordered = vec![
        rule("npm.b", "pkg:npm/left", "vers:npm/*", "low"),
        rule("npm.c", "pkg:npm/left", "vers:npm/*", "critical"),
        rule("npm.a", "pkg:npm/left", "vers:npm/*", "critical"),
    ];
    let check = create_dependency_checker(&ordered)(&json!({"purl": "pkg:npm/left"})).unwrap();
    let ids: Vec<&str> = check["findings"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|finding| finding["ruleId"].as_str())
        .collect();
    assert_eq!(ids, ["npm.a", "npm.c", "npm.b"]);
    assert_eq!(check["severity"], "critical");

    let ranged = vec![
        rule("npm.old", "pkg:npm/lib", "vers:npm/<3.0.0", "high"),
        rule(
            "npm.new",
            "pkg:npm/lib",
            "vers:npm/>=5.0.0|<6.0.0",
            "medium",
        ),
    ];
    let ranged_checker = create_dependency_checker(&ranged);
    let none = ranged_checker(&json!({"purl": "pkg:npm/lib"})).unwrap();
    assert_eq!(none["status"], "version-dependent");
    assert_eq!(none["findings"].as_array().unwrap().len(), 2);
    let old = ranged_checker(&json!({"purl": "pkg:npm/lib@2.9.0"})).unwrap();
    let old_ids: Vec<&str> = old["findings"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|finding| finding["ruleId"].as_str())
        .collect();
    assert_eq!(old_ids, ["npm.old"]);
    let middle = ranged_checker(&json!({"purl": "pkg:npm/lib@4.0.0"})).unwrap();
    assert_eq!(middle["status"], "not-affected");
    assert_eq!(middle["findings"], json!([]));
    assert!(middle.get("severity").is_none());
    let new = ranged_checker(&json!({"purl": "pkg:npm/lib@5.5.0"})).unwrap();
    let new_ids: Vec<&str> = new["findings"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|finding| finding["ruleId"].as_str())
        .collect();
    assert_eq!(new_ids, ["npm.new"]);
    let overridden =
        ranged_checker(&json!({"purl": "pkg:npm/lib@2.9.0", "version": "5.5.0"})).unwrap();
    assert_eq!(overridden["version"], "5.5.0");
    assert_eq!(overridden["findings"][0]["ruleId"], "npm.new");

    let universal = vec![
        rule("npm.all", "pkg:npm/gone", "vers:npm/*", "high"),
        rule("npm.range", "pkg:npm/gone", "vers:npm/<1.0.0", "critical"),
    ];
    let gone = create_dependency_checker(&universal)(&json!({"purl": "pkg:npm/gone"})).unwrap();
    assert_eq!(gone["status"], "affected");
    assert_eq!(gone["findings"].as_array().unwrap().len(), 1);
    assert_eq!(gone["findings"][0]["ruleId"], "npm.all");

    let pypi_rule = vec![rule(
        "pypi.django",
        "pkg:pypi/django-nose",
        "vers:pypi/*",
        "high",
    )];
    let pypi =
        create_dependency_checker(&pypi_rule)(&json!({"purl": "pkg:pypi/Django_Nose@1.4.7"}))
            .unwrap();
    assert_eq!(pypi["purl"], "pkg:pypi/django-nose");
    assert_eq!(pypi["status"], "affected");
    assert_eq!(pypi["version"], "1.4.7");

    let milestone = vec![json!({
        "id": "npm.phase",
        "ecosystem": "npm",
        "purl": "pkg:npm/request",
        "vers": "vers:npm/*",
        "event": "end-of-active-support",
        "title": "Title",
        "summary": "Summary.",
        "severity": "high",
        "sources": [{"title": "Source", "url": "https://example.com/source"}],
        "provenance": {"observedAt": "2026-10-16", "reviewedAt": "2026-10-16", "reviewer": "test", "method": "manual"}
    })];
    let filtered =
        create_dependency_checker(&milestone)(&json!({"purl": "pkg:npm/request"})).unwrap();
    assert_eq!(filtered["status"], "no-data");

    let empty =
        create_dependency_checker(&[])(&json!({"purl": "pkg:npm/left-pad", "version": "1.3.0"}))
            .unwrap();
    assert_eq!(empty["status"], "no-data");
    assert_eq!(empty["findings"], json!([]));
    assert!(empty.get("severity").is_none());

    let invalid = checker(&json!({"purl": "npm/request"})).unwrap_err();
    assert_eq!(invalid.name, "CheckDependencyError");
    assert_eq!(invalid.code.as_deref(), Some("invalid-purl"));
    assert!(invalid.message.contains("pkg:"));

    let invalid_version = ranged_checker(&json!({"purl": "pkg:npm/lib@latest"})).unwrap_err();
    assert_eq!(invalid_version.name, "CheckDependencyError");
    assert_eq!(invalid_version.code.as_deref(), Some("invalid-purl"));
    assert!(
        invalid_version
            .message
            .starts_with("\"latest\" is not a valid version for pkg:npm/lib: "),
        "{}",
        invalid_version.message
    );
}

#[test]
fn check_dependency_adds_data_info() {
    let result = check_dependency(&json!("pkg:npm/request@2.88.2")).unwrap();
    assert_eq!(result["schemaVersion"], "offing.check.v1");
    assert_eq!(result["purl"], "pkg:npm/request");
    assert_eq!(result["version"], "2.88.2");
    assert_eq!(result["status"], "affected");
    assert_eq!(
        result["findings"][0]["ruleId"],
        "npm.package.request.deprecated"
    );
    let data = result["data"].as_object().unwrap();
    for key in [
        "source",
        "version",
        "createdAt",
        "reviewedThrough",
        "ageDays",
        "stale",
    ] {
        assert!(data.contains_key(key), "missing data.{key}");
    }
}

#[test]
fn fix_hints_build_commands_versions_and_lines() {
    assert_eq!(
        package_fix_command("pkg:npm/%40hapi/joi@17.0.0", Some("joi")).as_deref(),
        Some("npm uninstall @hapi/joi && npm install joi")
    );
    assert_eq!(
        package_fix_command("pkg:pypi/sklearn", Some("scikit-learn")).as_deref(),
        Some("pip uninstall -y sklearn && pip install scikit-learn")
    );
    for replacement in [
        "URL",
        "Array.prototype.sort",
        "fetch",
        "latest",
        "url",
        "a or b",
        "x; rm -rf /",
        "-g",
        "fs",
        "path",
    ] {
        assert_eq!(
            package_fix_command("pkg:npm/request", Some(replacement)),
            None,
            "{replacement}"
        );
    }
    assert_eq!(package_fix_command("pkg:npm/a%20b", Some("pug")), None);
    assert_eq!(package_fix_command("pkg:npm/é@1", Some("pug")), None);
    assert_eq!(package_fix_command("pkg:cargo/a", Some("b")), None);
    assert_eq!(
        package_fix_command("pkg:npm/request", Some("request")),
        None
    );
    assert_eq!(package_fix_command("pkg:npm/request", None), None);
    let long_name = "a".repeat(240);
    let long_replacement = "b".repeat(240);
    assert_eq!(
        package_fix_command(&format!("pkg:npm/{long_name}"), Some(&long_replacement)),
        None
    );
    let short_name = "a".repeat(229);
    let short_replacement = "b".repeat(229);
    assert!(
        package_fix_command(&format!("pkg:npm/{short_name}"), Some(&short_replacement)).is_some()
    );

    assert_eq!(
        suggested_version_on(
            "github-actions.checkout.deprecated",
            Some("actions/checkout@v5"),
            false,
            None
        )
        .unwrap()
        .as_deref(),
        Some("v5")
    );
    assert_eq!(
        suggested_version_on(
            "github-actions.checkout.deprecated",
            Some("actions/checkout@v4.2.1"),
            false,
            None
        )
        .unwrap()
        .as_deref(),
        Some("v4.2.1")
    );
    assert_eq!(
        suggested_version_on(
            "github-actions.checkout.deprecated",
            Some("actions/checkout@main"),
            false,
            None
        )
        .unwrap(),
        None
    );
    assert_eq!(
        suggested_version("nodejs.runtime.eol-20", Some("22"), false).unwrap(),
        None
    );
    assert_eq!(
        suggested_version_on("npm.package.x.deprecated", None, true, Some("2026-01-01")).unwrap(),
        None
    );
    let schedule =
        suggested_version_on("nodejs.runtime.eol-20", None, true, Some("2026-01-01")).unwrap();
    let recommended = schedule.expect("bundled node schedule has a recommendation");
    assert!(!recommended.is_empty() && recommended.chars().all(|c| c.is_ascii_digit()));

    let finding = json!({
        "ruleId": "npm.package.jade.deprecated",
        "replacement": "pug"
    });
    let hint = fix_hint(&finding, Some("pkg:npm/jade@1.11.0"), false).unwrap();
    assert_eq!(hint.suggested_version, None);
    assert_eq!(
        hint.fix_command.as_deref(),
        Some("npm uninstall jade && npm install pug")
    );
    assert_eq!(
        fix_hint_value(&hint),
        json!({"fixCommand": "npm uninstall jade && npm install pug"})
    );
    let from_rule = fix_hint(&finding, None, false).unwrap();
    assert_eq!(from_rule.fix_command, hint.fix_command);
    assert_eq!(
        fix_hint_lines(&hint),
        vec!["   Run: npm uninstall jade && npm install pug"]
    );
    assert_eq!(
        fix_hint_lines_value(&fix_hint_value(&hint)),
        vec!["   Run: npm uninstall jade && npm install pug"]
    );
    assert_eq!(
        fix_hint_lines_value(&json!({"suggestedVersion": "24", "fixCommand": "npm install x"})),
        vec!["   Suggested version: 24", "   Run: npm install x"]
    );
    assert!(fix_hint_lines_value(&json!({})).is_empty());

    let action_finding = json!({
        "ruleId": "github-actions.checkout.deprecated",
        "replacement": "actions/checkout@v5",
        "title": "checkout v3 is deprecated"
    });
    let hinted = with_fix_hints(&[action_finding], false).unwrap();
    assert_eq!(hinted.len(), 1);
    assert_eq!(hinted[0]["title"], "checkout v3 is deprecated");
    assert_eq!(hinted[0]["suggestedVersion"], "v5");
    assert!(hinted[0].get("fixCommand").is_none());
    let hinted_on = with_fix_hints_on(
        &[json!({
            "ruleId": "github-actions.checkout.deprecated",
            "replacement": "actions/checkout@v4.2.1"
        })],
        false,
        "2026-01-01",
    )
    .unwrap();
    assert_eq!(hinted_on[0]["suggestedVersion"], "v4.2.1");
}

#[test]
fn cli_args_match_option_boundaries() {
    assert_eq!(
        guard_option_count(&strings(&[
            "--allow",
            "pkg:npm/a",
            "--fail-on",
            "high",
            "--force",
            "npm"
        ])),
        5
    );
    assert_eq!(guard_option_count(&strings(&["--verbose", "npm"])), 1);
    assert_eq!(guard_option_count(&strings(&["--allow"])), 1);
    assert_eq!(
        cli_option_args(&strings(&[
            "--debug",
            "guard",
            "--data-version",
            "bundled",
            "--verbose",
            "npm",
            "install"
        ])),
        strings(&["--debug", "guard", "--data-version", "bundled", "--verbose"])
    );
    assert_eq!(
        cli_option_args(&strings(&[
            "guard",
            "--allow",
            "pkg:npm/a",
            "npm",
            "install"
        ])),
        strings(&["guard", "--allow", "pkg:npm/a"])
    );
    assert_eq!(
        cli_option_args(&strings(&["--debug", "scan", "--json"])),
        strings(&["--debug", "scan", "--json"])
    );
    assert_eq!(
        cli_option_args(&strings(&["--debug"])),
        strings(&["--debug"])
    );
}
