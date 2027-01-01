mod package_common;

use offing::port::detectors::php;
use offing::port::upgrade::composer_lock;
use package_common::{
    TempRepo, TestBoundary, analysis_triplets, assert_detector_conformance,
    assert_deterministic_analysis, context, empty_boundary, registry_rules, summary_of,
    unclassified_paths, usage_json,
};
use serde_json::{Value, json};

fn php_analysis(
    root: &str,
    rules: &[Value],
    boundary: &TestBoundary,
) -> offing::types::DetectorAnalysis {
    php::index::analyze_with_rules(&context(root), rules, boundary).unwrap()
}

#[test]
fn php_detector_reports_positive_fixture_pins_and_scheduled_zero_findings() {
    let rules = registry_rules("php");
    let positive = TempRepo::fixture("php-positive", "tests/fixtures/php/positive");
    let analysis = php_analysis(positive.path(), &rules, &empty_boundary());
    assert_eq!(
        analysis_triplets(&analysis),
        vec![
            (
                "php.runtime.eol-7.4".to_owned(),
                ".php-version".to_owned(),
                1.0
            ),
            (
                "php.runtime.eol-7.4".to_owned(),
                ".tool-versions".to_owned(),
                2.0
            ),
            (
                "php.runtime.eol-7.4".to_owned(),
                "composer.json".to_owned(),
                13.0
            ),
            (
                "php.runtime.eol-7.4".to_owned(),
                "composer.lock".to_owned(),
                25.0
            ),
        ]
    );
    assert!(summary_of(&analysis.findings[0]).contains("PHP 7.4.33"));

    let zero = TempRepo::fixture("php-zero", "tests/fixtures/php/zero");
    let analysis = php_analysis(zero.path(), &rules, &empty_boundary());
    assert_eq!(
        analysis_triplets(&analysis),
        vec![
            (
                "php.runtime.eol-8.3".to_owned(),
                ".php-version".to_owned(),
                1.0
            ),
            (
                "php.runtime.eol-8.3".to_owned(),
                ".tool-versions".to_owned(),
                2.0
            ),
            (
                "php.runtime.eol-8.3".to_owned(),
                "composer.json".to_owned(),
                9.0
            ),
            (
                "php.runtime.eol-8.3".to_owned(),
                "composer.lock".to_owned(),
                11.0
            ),
        ]
    );

    for directory in ["negative", "malformed"] {
        let repo = TempRepo::fixture("php-clean", &format!("tests/fixtures/php/{directory}"));
        let analysis = php_analysis(repo.path(), &rules, &empty_boundary());
        assert!(analysis.findings.is_empty(), "{directory}");
    }
}

#[test]
fn php_fixtures_satisfy_detector_conformance() {
    let rules = registry_rules("php");
    for (label, path) in [
        ("positive", "tests/fixtures/php/positive"),
        ("zero", "tests/fixtures/php/zero"),
        ("negative", "tests/fixtures/php/negative"),
        ("malformed", "tests/fixtures/php/malformed"),
    ] {
        let repo = TempRepo::fixture(&format!("php-conformance-{label}"), path);
        let first = php_analysis(repo.path(), &rules, &empty_boundary());
        let second = php_analysis(repo.path(), &rules, &empty_boundary());
        assert_detector_conformance(repo.path(), &first);
        assert_deterministic_analysis(&first, &second);
    }
}

#[test]
fn php_require_constraint_platform_pin_and_phpenv_prefix() {
    let rules = registry_rules("php");
    let repo = TempRepo::with_files(
        "php-require",
        &[(
            "composer.json",
            "{\n  \"require\": {\n    \"php\": \">=7.4\"\n  },\n  \"config\": {\n    \"platform\": {\n      \"php\": \"7.4.33\"\n    }\n  }\n}\n",
        )],
    );
    let analysis = php_analysis(repo.path(), &rules, &empty_boundary());
    assert_eq!(
        analysis_triplets(&analysis),
        vec![(
            "php.runtime.eol-7.4".to_owned(),
            "composer.json".to_owned(),
            7.0
        )]
    );

    let constraint_cases = [
        ("^7.3", Some(("php.runtime.eol-7.4", 3.0))),
        ("~7.0", Some(("php.runtime.eol-7.4", 3.0))),
        (">=7.0 <7.3", Some(("php.runtime.eol-7.2", 3.0))),
        ("^7.3 || ^8.0", None),
        ("^7.4 || >=8.1", None),
        (">=7.0", None),
    ];
    for (constraint, expected) in constraint_cases {
        let repo = TempRepo::with_files(
            "php-constraint",
            &[(
                "composer.json",
                &format!("{{\n  \"require\": {{\n    \"php\": \"{constraint}\"\n  }}\n}}\n"),
            )],
        );
        let analysis = php_analysis(repo.path(), &rules, &empty_boundary());
        let actual = analysis.findings.first().map(|finding| {
            (
                finding.rule_id.as_str(),
                finding.location.line.unwrap_or(0.0),
            )
        });
        assert_eq!(actual, expected, "{constraint}");
    }

    let repo = TempRepo::with_files("php-phpenv", &[(".php-version", "php-7.4.33\n")]);
    let analysis = php_analysis(repo.path(), &rules, &empty_boundary());
    assert_eq!(
        analysis_triplets(&analysis),
        vec![(
            "php.runtime.eol-7.4".to_owned(),
            ".php-version".to_owned(),
            1.0
        )]
    );
    assert!(summary_of(&analysis.findings[0]).contains("pins PHP 7.4.33."));
}

fn package_rule(id: &str, name: &str, vers: &str) -> Value {
    json!({
        "id": id,
        "ecosystem": "php",
        "purl": format!("pkg:composer/{name}"),
        "vers": vers,
        "event": "deprecated",
        "title": format!("{name} is abandoned"),
        "summary": "The package is no longer maintained.",
        "severity": "high",
        "replacement": "A maintained package",
        "sources": [{"title": "Example lifecycle", "url": "https://example.com/abandoned"}],
        "provenance": {"observedAt": "2026-10-19", "reviewedAt": "2026-10-19", "reviewer": "test", "method": "manual"}
    })
}

#[test]
fn php_malformed_rule_does_not_hide_a_later_match() {
    let base = registry_rules("php")
        .into_iter()
        .find(|rule| rule["id"] == "php.runtime.eol-7.4")
        .unwrap();
    let mut malformed = base.clone();
    malformed["id"] = json!("php.runtime.malformed");
    malformed["vers"] = json!("vers:composer/not-a-version");
    let repo = TempRepo::with_files("php-malformed-rule", &[(".php-version", "7.4.33\n")]);
    let boundary = empty_boundary();
    let analysis = php_analysis(repo.path(), &[malformed, base], &boundary);
    assert_eq!(analysis.findings[0].rule_id, "php.runtime.eol-7.4");
}

#[test]
fn php_declared_package_requires_every_version_rule_and_locked_package_uses_version_range() {
    let every = package_rule(
        "php.package.example.abandoned",
        "example/pkg",
        "vers:composer/*",
    );
    let ranged = package_rule(
        "php.package.example.one",
        "example/pkg",
        "vers:composer/>=1.0.0|<2.0.0",
    );
    let repo = TempRepo::with_files(
        "php-declared",
        &[(
            "composer.json",
            "{\n  \"require\": {\n    \"example/pkg\": \"1.2.3\"\n  }\n}\n",
        )],
    );
    let boundary = empty_boundary();
    let analysis = php_analysis(repo.path(), &[ranged.clone(), every], &boundary);
    assert_eq!(
        analysis_triplets(&analysis),
        vec![(
            "php.package.example.abandoned".to_owned(),
            "composer.json".to_owned(),
            3.0
        )]
    );
    assert!(
        summary_of(&analysis.findings[0]).contains("composer.json declares example/pkg 1.2.3.")
    );

    let locked = TempRepo::with_files(
        "php-locked",
        &[(
            "composer.lock",
            "{\n  \"packages\": [\n    {\n      \"name\": \"example/pkg\",\n      \"version\": \"1.2.3\"\n    }\n  ]\n}\n",
        )],
    );
    let analysis = php_analysis(locked.path(), &[ranged], &boundary);
    assert_eq!(
        analysis_triplets(&analysis),
        vec![(
            "php.package.example.one".to_owned(),
            "composer.lock".to_owned(),
            5.0
        )]
    );
}

#[test]
fn php_swiftmailer_rule_resolves_locked_version_and_ignores_abandoned_flag() {
    let rules = registry_rules("php");
    let repo = TempRepo::with_files(
        "php-swift",
        &[(
            "composer.lock",
            "{\n  \"packages\": [\n    {\n      \"name\": \"swiftmailer/swiftmailer\",\n      \"version\": \"v6.2.7\"\n    }\n  ]\n}\n",
        )],
    );
    let analysis = php_analysis(repo.path(), &rules, &empty_boundary());
    assert_eq!(
        analysis_triplets(&analysis),
        vec![(
            "php.package.swiftmailer.swiftmailer.abandoned".to_owned(),
            "composer.lock".to_owned(),
            5.0
        )]
    );
    assert!(
        summary_of(&analysis.findings[0])
            .contains("composer.lock resolves swiftmailer/swiftmailer v6.2.7.")
    );

    let abandoned = TempRepo::with_files(
        "php-abandoned",
        &[(
            "composer.lock",
            "{\n  \"packages\": [\n    {\n      \"name\": \"old/abandoned\",\n      \"version\": \"1.0.0\",\n      \"abandoned\": \"new/replacement\"\n    }\n  ]\n}\n",
        )],
    );
    let analysis = php_analysis(abandoned.path(), &rules, &empty_boundary());
    assert!(analysis.findings.is_empty());
}

#[test]
fn php_usage_attachment_and_dynamic_references() {
    let rules = registry_rules("php");
    let repo = TempRepo::with_files(
        "php-usage",
        &[(
            "composer.lock",
            "{\n  \"packages\": [\n    {\n      \"name\": \"swiftmailer/swiftmailer\",\n      \"version\": \"v6.2.7\"\n    }\n  ]\n}\n",
        )],
    );
    let boundary = TestBoundary::new()
        .with_usages(&[(
            "php.package.swiftmailer.swiftmailer.abandoned:composer.lock:5",
            vec![usage_json(
                "src/mail.php",
                2.0,
                "php",
                "import",
                "Swift_Mailer",
            )],
        )])
        .with_dynamic(vec![json!({
            "path": "src/mail.php",
            "line": 3,
            "column": 5,
            "reference": "new $class",
            "reason": "dynamic class name"
        })]);
    let analysis = php_analysis(repo.path(), &rules, &boundary);
    let finding = &analysis.findings[0];
    assert_eq!(finding.usages.as_ref().map(Vec::len), Some(1));
    assert_eq!(
        finding.impact.as_ref().map(|impact| impact.usage_count),
        Some(1.0)
    );
    assert_eq!(analysis.unclassified.len(), 1);
    let reference = &analysis.unclassified[0];
    assert_eq!(reference.component, "php");
    assert_eq!(reference.location.path, "src/mail.php");
    assert_eq!(reference.location.line, Some(3.0));
    assert_eq!(reference.location.column, Some(5.0));
}

#[test]
fn php_nested_projects_skip_vendored_fixtures_and_missing_files_are_empty() {
    let rules = registry_rules("php");
    let repo = TempRepo::with_files(
        "php-nested",
        &[
            ("apps/api/.php-version", "7.4.33\n"),
            (
                "vendor/lib/composer.json",
                "{\"require\":{\"php\":\"7.4.33\"}}\n",
            ),
            ("tests/fixtures/old/.php-version", "7.4.33\n"),
        ],
    );
    #[cfg(unix)]
    let _ = std::os::unix::fs::symlink(
        std::path::Path::new(repo.path()).join("apps"),
        std::path::Path::new(repo.path()).join("linked"),
    );
    let analysis = php_analysis(repo.path(), &rules, &empty_boundary());
    assert_eq!(analysis.findings[0].location.path, "apps/api/.php-version");
    assert_eq!(analysis.findings.len(), 1);

    let empty = TempRepo::with_files("php-empty", &[("README.md", "x\n")]);
    let analysis = php_analysis(empty.path(), &rules, &empty_boundary());
    assert!(analysis.findings.is_empty());
    assert!(analysis.unclassified.is_empty());
    let _ = unclassified_paths(&analysis.unclassified);
}

#[test]
fn php_laravel_fixtures_report_each_retired_major() {
    let all = registry_rules("php");
    let laravel: Vec<Value> = all
        .into_iter()
        .filter(|rule| rule["purl"] == "pkg:composer/laravel/framework")
        .collect();
    let cases = [
        (10, "php.package.laravel.framework-10.end-of-support"),
        (11, "php.package.laravel.framework-11.end-of-support"),
        (12, "php.package.laravel.framework-12.end-of-support"),
        (13, "php.package.laravel.framework-13.end-of-support"),
    ];
    for (major, expected) in cases {
        let repo = TempRepo::fixture(
            &format!("php-laravel-{major}"),
            &format!("tests/fixtures/php/laravel/v{major}"),
        );
        let analysis = php_analysis(repo.path(), &laravel, &empty_boundary());
        assert_eq!(
            analysis
                .findings
                .iter()
                .map(|finding| finding.rule_id.as_str())
                .collect::<Vec<_>>(),
            vec![expected]
        );
    }
}

#[test]
fn php_drupal_and_wordpress_fixtures() {
    let rules = registry_rules("php");
    let drupal = TempRepo::fixture("php-drupal", "tests/fixtures/drupal/positive");
    let analysis = php_analysis(drupal.path(), &rules, &empty_boundary());
    assert_eq!(
        analysis_triplets(&analysis),
        vec![
            (
                "php.drupal.end-of-life-9".to_owned(),
                "composer.json".to_owned(),
                3.0
            ),
            (
                "php.drupal.end-of-life-7".to_owned(),
                "legacy.info".to_owned(),
                2.0
            ),
            (
                "php.drupal.end-of-life-9".to_owned(),
                "modules/custom/site/site.info.yml".to_owned(),
                3.0
            ),
        ]
    );
    let zero = TempRepo::fixture("php-drupal-zero", "tests/fixtures/drupal/zero");
    assert!(
        php_analysis(zero.path(), &rules, &empty_boundary())
            .findings
            .is_empty()
    );

    let wordpress = TempRepo::fixture("php-wordpress", "tests/fixtures/wordpress/positive");
    let analysis = php_analysis(wordpress.path(), &rules, &empty_boundary());
    assert_eq!(
        analysis_triplets(&analysis),
        vec![
            (
                "php.magento.end-of-life-2.3".to_owned(),
                "composer.json".to_owned(),
                3.0
            ),
            (
                "php.runtime.eol-7.4".to_owned(),
                "plugin/plugin.php".to_owned(),
                4.0
            ),
            (
                "php.wordpress.end-of-support-4.7-7.1".to_owned(),
                "plugin/readme.txt".to_owned(),
                3.0
            ),
            (
                "php.wordpress.end-of-life-4.1-4.6".to_owned(),
                "wordpress/wp-includes/version.php".to_owned(),
                2.0
            ),
        ]
    );
    let zero = TempRepo::fixture("php-wordpress-zero", "tests/fixtures/wordpress/zero");
    assert!(
        php_analysis(zero.path(), &rules, &empty_boundary())
            .findings
            .is_empty()
    );
}

#[test]
fn composer_lock_analyzer_matches_fixtures() {
    let target = json!({"runtime": "php", "version": "8.4"});
    let blocked = TempRepo::fixture(
        "composer-blocked",
        "tests/fixtures/upgrade/composer-lock/blocked",
    );
    let issues = composer_lock::analyze(blocked.path(), &target).unwrap();
    let summary: Vec<(String, String, f64, String)> = issues
        .iter()
        .map(|issue| {
            (
                issue["level"].as_str().unwrap_or("").to_owned(),
                issue["subject"].as_str().unwrap_or("").to_owned(),
                issue["line"].as_f64().unwrap_or(0.0),
                issue["reason"].as_str().unwrap_or("").to_owned(),
            )
        })
        .collect();
    assert_eq!(
        summary,
        vec![
            (
                "blocker".to_owned(),
                "acme/http-client@2.1.0".to_owned(),
                9.0,
                "acme/http-client@2.1.0 requires php ^7.4, which excludes PHP 8.4.".to_owned()
            ),
            (
                "warning".to_owned(),
                "acme/test-helper@3.0.0".to_owned(),
                19.0,
                "acme/test-helper@3.0.0 requires php >=8.5, which excludes PHP 8.4.".to_owned()
            ),
            (
                "blocker".to_owned(),
                "platform.php".to_owned(),
                24.0,
                "The lockfile records platform.php >=8.5, which excludes PHP 8.4.".to_owned()
            ),
            (
                "blocker".to_owned(),
                "platform-overrides.php".to_owned(),
                27.0,
                "The lockfile records platform-overrides.php 8.5.0, which excludes PHP 8.4."
                    .to_owned()
            ),
        ]
    );

    let ready = TempRepo::fixture(
        "composer-ready",
        "tests/fixtures/upgrade/composer-lock/ready",
    );
    assert!(
        composer_lock::analyze(ready.path(), &target)
            .unwrap()
            .is_empty()
    );

    let manifest = TempRepo::fixture(
        "composer-manifest",
        "tests/fixtures/upgrade/composer-lock/manifest",
    );
    let issues = composer_lock::analyze(manifest.path(), &target).unwrap();
    assert_eq!(issues[0]["subject"], "composer.json");
    assert_eq!(issues[0]["line"].as_f64(), Some(4.0));
    assert_eq!(issues[0]["evidence"]["kind"], "manifest");

    let unknown = TempRepo::fixture(
        "composer-unknown",
        "tests/fixtures/upgrade/composer-lock/unknown",
    );
    let issues = composer_lock::analyze(unknown.path(), &target).unwrap();
    assert_eq!(issues[0]["level"], "unknown");
    assert_eq!(issues[0]["line"].as_f64(), Some(6.0));

    let target_fixture = TempRepo::fixture(
        "composer-target",
        "tests/fixtures/upgrade/composer-lock/target",
    );
    assert!(
        composer_lock::analyze(target_fixture.path(), &target)
            .unwrap()
            .is_empty()
    );
    let exact = json!({"runtime": "php", "version": "8.4.0"});
    assert_eq!(
        composer_lock::analyze(target_fixture.path(), &exact)
            .unwrap()
            .len(),
        1
    );
    assert!(composer_lock::applies(ready.path()).unwrap());
    let fixture_root = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/upgrade/composer-lock"
    );
    assert!(!composer_lock::applies(fixture_root).unwrap());
}

#[test]
fn composer_lock_analyzer_reads_every_term_form_and_dedupes() {
    let repo = TempRepo::with_files(
        "composer-terms",
        &[
            (
                "composer.lock",
                "{\n  \"packages\": [\n    { \"name\": \"acme/caret\", \"version\": \"1.0.0\", \"require\": { \"php\": \"^7.0\" } },\n    { \"name\": \"acme/tilde\", \"version\": \"2.0.0\", \"require\": { \"php\": \"~8.0.0\" } },\n    { \"name\": \"acme/wildcard\", \"version\": \"3.0.0\", \"require\": { \"php\": \"8.3.*\" } },\n    { \"name\": \"acme/range\", \"version\": \"4.0.0\", \"require\": { \"php\": \">=8.0 <8.2\" } },\n    { \"name\": \"acme/hyphen\", \"version\": \"5.0.0\", \"require\": { \"php\": \"1.0 - 2.0\" } },\n    { \"name\": \"acme/any\", \"version\": \"6.0.0\", \"require\": { \"php\": \"*\" } },\n    { \"name\": \"acme/not-equal\", \"version\": \"7.0.0\", \"require\": { \"php\": \"<>8.3\" } },\n    { \"name\": \"acme/unreadable\", \"version\": \"8.0.0\", \"require\": { \"php\": \"banana\" } },\n    { \"name\": \"acme/caret\", \"version\": \"1.0.0\", \"require\": { \"php\": \"^7.0\" } }\n  ],\n  \"packages-dev\": [\n    { \"name\": \"acme/phpunit\", \"version\": \"9.0.0\", \"require\": { \"php\": \"^5.0\" } }\n  ],\n  \"platform\": { \"php\": \">=8.0 <8.2\" },\n  \"platform-overrides\": { \"php\": \"^7.4\" }\n}\n",
            ),
            (
                "composer.json",
                "{\n  \"require\": {\n    \"php\": \"~8.3.0\"\n  }\n}\n",
            ),
        ],
    );
    let issues =
        composer_lock::analyze(repo.path(), &json!({"runtime": "php", "version": "8.4"})).unwrap();
    let rows: Vec<(String, String, String)> = issues
        .iter()
        .map(|issue| {
            (
                issue["level"].as_str().unwrap_or("").to_owned(),
                issue["subject"].as_str().unwrap_or("").to_owned(),
                issue["evidence"]["value"].as_str().unwrap_or("").to_owned(),
            )
        })
        .collect();
    assert_eq!(
        rows,
        vec![
            (
                "blocker".into(),
                "acme/caret@1.0.0".into(),
                "require.php: ^7.0".into()
            ),
            (
                "blocker".into(),
                "acme/tilde@2.0.0".into(),
                "require.php: ~8.0.0".into()
            ),
            (
                "blocker".into(),
                "acme/wildcard@3.0.0".into(),
                "require.php: 8.3.*".into()
            ),
            (
                "blocker".into(),
                "acme/range@4.0.0".into(),
                "require.php: >=8.0 <8.2".into()
            ),
            (
                "blocker".into(),
                "acme/hyphen@5.0.0".into(),
                "require.php: 1.0 - 2.0".into()
            ),
            (
                "unknown".into(),
                "acme/unreadable@8.0.0".into(),
                "require.php: banana".into()
            ),
            (
                "warning".into(),
                "acme/phpunit@9.0.0".into(),
                "require.php: ^5.0".into()
            ),
            (
                "blocker".into(),
                "platform.php".into(),
                "platform.php: >=8.0 <8.2".into()
            ),
            (
                "blocker".into(),
                "platform-overrides.php".into(),
                "platform-overrides.php: ^7.4".into()
            ),
            (
                "blocker".into(),
                "composer.json".into(),
                "require.php: ~8.3.0".into()
            ),
        ]
    );
    assert!(
        composer_lock::analyze(repo.path(), &json!({"runtime": "nodejs", "version": "22"}))
            .unwrap()
            .is_empty()
    );
    assert!(
        composer_lock::analyze(repo.path(), &json!({"runtime": "php", "version": "banana"}))
            .unwrap()
            .is_empty()
    );
}
