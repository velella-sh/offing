mod package_common;

use offing::port::detectors::android::index::{
    analyze_with_rules as android_analyze, android_detector_analyze,
};
use offing::port::detectors::dotnet::index::{
    analyze_with_rules as dotnet_analyze, dotnet_detector_analyze, dotnet_files, target_version,
};
use offing::port::detectors::java::index::{
    analyze_with_rules as java_analyze, java_detector_analyze,
};
use offing::port::detectors::ruby::index::{
    RubyUsageBoundary, analyze_with_rules as ruby_analyze, display_runtime_version,
    ruby_detector_analyze, runtime_version,
};
use offing::port::detectors::scala::index::{
    analyze_with_rules as scala_analyze, scala_detector_analyze,
};
use offing::port::required::CoreResult;
use offing::types::{DetectorAnalysis, DetectorInputs};
use package_common::{
    TempRepo, TestBoundary, analysis_triplets, assert_detector_conformance,
    assert_deterministic_analysis, context, empty_boundary, registry_rules, usage_json,
};
use serde_json::{Value, json};

impl RubyUsageBoundary for TestBoundary {
    fn find_ruby_dynamic_references(&self, _root: &str) -> CoreResult<Vec<Value>> {
        Ok(self.dynamic.clone())
    }
}

fn android_rules() -> Vec<Value> {
    registry_rules("android")
}
fn dotnet_rules() -> Vec<Value> {
    registry_rules("dotnet")
}
fn java_rules() -> Vec<Value> {
    registry_rules("java")
}
fn ruby_rules() -> Vec<Value> {
    registry_rules("ruby")
}
fn scala_rules() -> Vec<Value> {
    registry_rules("scala")
}

fn triplets(analysis: &DetectorAnalysis) -> Vec<(String, String, u64)> {
    analysis_triplets(analysis)
        .into_iter()
        .map(|(rule, path, line)| (rule, path, line as u64))
        .collect()
}

type FindingRef<'a> = (&'a str, &'a str, u64);
type UnclassifiedRef<'a> = (&'a str, &'a str, &'a str, u64);
type GradleExpectation<'a> = (
    &'a str,
    &'a [FindingRef<'a>],
    &'a [UnclassifiedRef<'a>],
    &'a [FindingRef<'a>],
    &'a [UnclassifiedRef<'a>],
);

fn finding_refs(analysis: &DetectorAnalysis) -> Vec<FindingRef<'_>> {
    analysis
        .findings
        .iter()
        .map(|finding| {
            (
                finding.rule_id.as_str(),
                finding.location.path.as_str(),
                finding.location.line.unwrap_or(0.0) as u64,
            )
        })
        .collect()
}

fn unclassified_refs(analysis: &DetectorAnalysis) -> Vec<UnclassifiedRef<'_>> {
    analysis
        .unclassified
        .iter()
        .map(|reference| {
            (
                reference.component.as_str(),
                reference.reference.as_str(),
                reference.location.path.as_str(),
                reference.location.line.unwrap_or(0.0) as u64,
            )
        })
        .collect()
}

#[test]
fn android_fixtures_match_baseline_findings_and_are_conformant() {
    let rules = android_rules();
    for (fixture, expected) in [
        (
            "positive",
            vec![
                (
                    "android.target-sdk.existing.default-below-35".to_owned(),
                    "build.gradle".to_owned(),
                    12,
                ),
                (
                    "android.play-billing.version-5".to_owned(),
                    "build.gradle".to_owned(),
                    19,
                ),
                (
                    "android.target-sdk.existing.default-below-35".to_owned(),
                    "build.gradle.kts".to_owned(),
                    12,
                ),
                (
                    "android.play-billing.version-5".to_owned(),
                    "build.gradle.kts".to_owned(),
                    19,
                ),
            ],
        ),
        ("negative", vec![]),
        ("zero", vec![]),
        ("malformed", vec![]),
    ] {
        let repo = TempRepo::fixture(
            &format!("android-fixture-{fixture}"),
            &format!("tests/fixtures/android/{fixture}"),
        );
        let first = android_analyze(&context(repo.path()), &rules, &empty_boundary()).unwrap();
        let second = android_analyze(&context(repo.path()), &rules, &empty_boundary()).unwrap();
        assert_eq!(triplets(&first), expected, "{fixture}");
        assert_detector_conformance(repo.path(), &first);
        assert_deterministic_analysis(&first, &second);
        if fixture == "positive" {
            assert_eq!(first.unclassified.len(), 3);
            assert!(first.unclassified.iter().all(|item| {
                item.component == "pkg:generic/android/agp"
                    && item
                        .reason
                        .contains("no lifecycle rule for Android Gradle Plugin")
            }));
            assert!(
                first.findings[0]
                    .summary
                    .starts_with("build.gradle declares targetSdk 34. ")
            );
        } else if fixture == "zero" {
            assert_eq!(first.unclassified.len(), 3);
            assert!(first.unclassified.iter().all(|item| {
                item.component == "pkg:generic/android/agp"
                    && item
                        .reason
                        .contains("no lifecycle rule for Android Gradle Plugin")
            }));
        } else {
            assert!(first.unclassified.is_empty(), "{fixture}");
        }
    }
}

#[test]
fn android_play_billing_and_rule_matching_match_the_baseline() {
    let rules = android_rules();
    let billing5 = rules
        .iter()
        .find(|rule| rule["id"] == "android.play-billing.version-5")
        .unwrap();
    let groovy = TempRepo::with_files(
        "android-billing-groovy",
        &[(
            "app/build.gradle",
            "dependencies {\n    implementation 'com.android.billingclient:billing:5.2.1'\n}\n",
        )],
    );
    let analysis = android_analyze(&context(groovy.path()), &rules, &empty_boundary()).unwrap();
    assert_eq!(
        triplets(&analysis),
        vec![(
            "android.play-billing.version-5".to_owned(),
            "app/build.gradle".to_owned(),
            2
        )]
    );
    assert_eq!(analysis.findings[0].severity, offing::types::Severity::High);
    assert_eq!(
        analysis.findings[0].summary,
        format!(
            "app/build.gradle declares com.android.billingclient:billing:5.2.1. {}",
            billing5["summary"].as_str().unwrap()
        )
    );
    let kotlin = TempRepo::with_files(
        "android-billing-kotlin",
        &[(
            "app/build.gradle.kts",
            "dependencies {\n    implementation(\"com.android.billingclient:billing:8.1.0\")\n}\n",
        )],
    );
    let analysis = android_analyze(&context(kotlin.path()), &rules, &empty_boundary()).unwrap();
    assert_eq!(
        triplets(&analysis),
        vec![(
            "android.play-billing.version-8".to_owned(),
            "app/build.gradle.kts".to_owned(),
            2
        )]
    );
    assert_eq!(analysis.findings[0].severity, offing::types::Severity::Low);

    let quiet = TempRepo::with_files(
        "android-billing-quiet",
        &[(
            "build.gradle",
            "dependencies {\n    implementation 'com.android.billingclient:billing:10.0.0'\n    implementation 'com.example:other:5.2.1'\n}\n",
        )],
    );
    assert!(
        android_analyze(&context(quiet.path()), &rules, &empty_boundary())
            .unwrap()
            .findings
            .is_empty()
    );
}

fn android_rule(overrides: Value) -> Value {
    let mut rule = json!({
        "id": "android.target-sdk.below-35",
        "ecosystem": "android",
        "purl": "pkg:generic/android/targetSdk",
        "vers": "vers:intdot/<35",
        "event": "end-of-support",
        "title": "targetSdk below 35",
        "summary": "A target API level rule.",
        "severity": "high",
        "replacement": "targetSdk 35",
        "sources": [{"title": "Example target API page", "url": "https://example.com/target-sdk"}],
        "provenance": {"observedAt": "2026-10-20", "reviewedAt": "2026-10-20", "reviewer": "test", "method": "manual"}
    });
    for (key, value) in overrides.as_object().unwrap() {
        rule.as_object_mut()
            .unwrap()
            .insert(key.clone(), value.clone());
    }
    rule
}

#[test]
fn android_injected_rules_match_by_purl_and_skip_bad_rules() {
    let rules = vec![
        android_rule(json!({})),
        android_rule(json!({
            "id": "android.agp.8",
            "purl": "pkg:generic/android/agp",
            "vers": "vers:maven/>=8.0.0|<9.0.0",
            "title": "AGP 8",
            "summary": "An AGP rule."
        })),
        android_rule(json!({
            "id": "android.kotlin.catalog",
            "purl": "pkg:generic/android/kotlin",
            "vers": "vers:maven/>=1.9.0|<2.0.0",
            "title": "Kotlin catalog",
            "summary": "A catalog rule."
        })),
    ];
    let repo = TempRepo::with_files(
        "android-injected",
        &[
            (
                "app/build.gradle",
                "android {\n    compileSdk 34\n    defaultConfig { targetSdk 34 }\n}\n",
            ),
            (
                "settings.gradle.kts",
                "plugins {\n    id(\"com.android.application\") version \"8.5.2\" apply false\n    id(\"org.jetbrains.kotlin.android\") version \"1.9.24\" apply false\n}\n",
            ),
            (
                "gradle/libs.versions.toml",
                "[versions]\nagp = \"8.5.2\"\nkotlin = \"1.9.24\"\n",
            ),
        ],
    );
    let analysis = android_analyze(&context(repo.path()), &rules, &empty_boundary()).unwrap();
    assert_eq!(
        triplets(&analysis),
        vec![
            (
                "android.target-sdk.below-35".to_owned(),
                "app/build.gradle".to_owned(),
                3
            ),
            (
                "android.agp.8".to_owned(),
                "gradle/libs.versions.toml".to_owned(),
                2
            ),
            (
                "android.kotlin.catalog".to_owned(),
                "gradle/libs.versions.toml".to_owned(),
                3
            ),
            (
                "android.agp.8".to_owned(),
                "settings.gradle.kts".to_owned(),
                2
            ),
        ]
    );
    let kotlin_and = vec![android_rule(json!({
        "id": "android.kotlin-android.1",
        "purl": "pkg:generic/android/kotlin-android",
        "vers": "vers:maven/>=1.0.0|<2.0.0",
        "summary": "A plugin rule."
    }))];
    let repo = TempRepo::with_files(
        "android-kotlin-android",
        &[
            (
                "settings.gradle",
                "plugins {\n    id 'org.jetbrains.kotlin.android' version '1.9.24' apply false\n}\n",
            ),
            (
                "gradle/libs.versions.toml",
                "[versions]\nkotlin = \"1.9.24\"\n",
            ),
        ],
    );
    let analysis = android_analyze(&context(repo.path()), &kotlin_and, &empty_boundary()).unwrap();
    assert_eq!(
        triplets(&analysis),
        vec![(
            "android.kotlin-android.1".to_owned(),
            "settings.gradle".to_owned(),
            2
        )]
    );
    let billing5 = android_rules()
        .into_iter()
        .find(|rule| rule["id"] == "android.play-billing.version-5")
        .unwrap();
    let mut malformed = billing5.clone();
    malformed["id"] = json!("android.play-billing.malformed");
    malformed["vers"] = json!("not-a-vers");
    let repo = TempRepo::with_files(
        "android-malformed-rule",
        &[(
            "build.gradle",
            "dependencies { implementation 'com.android.billingclient:billing:5.2.1' }\n",
        )],
    );
    let analysis = android_analyze(
        &context(repo.path()),
        &[malformed, billing5],
        &empty_boundary(),
    )
    .unwrap();
    assert_eq!(
        analysis
            .findings
            .iter()
            .map(|finding| finding.rule_id.as_str())
            .collect::<Vec<_>>(),
        ["android.play-billing.version-5"]
    );
    let invalid = vec![android_rule(json!({"purl": "not-a-purl"}))];
    let repo = TempRepo::with_files(
        "android-invalid-purl",
        &[(
            "app/build.gradle",
            "android { defaultConfig { targetSdk 34 } }\n",
        )],
    );
    assert!(
        android_analyze(&context(repo.path()), &invalid, &empty_boundary())
            .unwrap()
            .findings
            .is_empty()
    );
    let map = TempRepo::with_files(
        "android-map",
        &[(
            "build.gradle",
            "dependencies {\n    implementation group: 'com.android.billingclient', name: 'billing', version: '5.2.1'\n    // implementation 'com.android.billingclient:billing:5.2.1'\n}\n",
        )],
    );
    assert!(
        android_analyze(&context(map.path()), &android_rules(), &empty_boundary())
            .unwrap()
            .findings
            .is_empty()
    );
    let empty = TempRepo::with_files("android-empty", &[("README.md", "x\n")]);
    assert!(
        android_detector_analyze(&context(empty.path()))
            .unwrap()
            .findings
            .is_empty()
    );
}

#[test]
fn android_usage_matchers_attach_injected_usages() {
    let mut rule = android_rules()
        .into_iter()
        .find(|rule| rule["id"] == "android.play-billing.version-5")
        .unwrap();
    rule["usage"] = json!([{"kind": "import", "language": "kotlin", "module": "com.android.billingclient.api"}]);
    let repo = TempRepo::with_files(
        "android-usage",
        &[
            (
                "app/build.gradle",
                "dependencies {\n    implementation 'com.android.billingclient:billing:5.2.1'\n}\n",
            ),
            (
                "app/src/Billing.kt",
                "import com.android.billingclient.api.BillingClient\n",
            ),
        ],
    );
    let boundary = TestBoundary::new().with_usages(&[(
        "android.play-billing.version-5:app/build.gradle:2",
        vec![usage_json(
            "app/src/Billing.kt",
            1.0,
            "kotlin",
            "import",
            "com.android.billingclient.api",
        )],
    )]);
    let analysis = android_analyze(&context(repo.path()), &[rule], &boundary).unwrap();
    assert_eq!(analysis.findings.len(), 1);
    assert_eq!(analysis.findings[0].usages.as_ref().unwrap().len(), 1);
    assert_eq!(
        analysis.findings[0].usages.as_ref().unwrap()[0]
            .location
            .path,
        "app/src/Billing.kt"
    );
    let inputs: DetectorInputs =
        serde_json::from_value(offing::port::detectors::android::index::android_detector_inputs())
            .unwrap();
    assert_eq!(
        inputs.file_names.unwrap(),
        vec![
            "build.gradle",
            "build.gradle.kts",
            "settings.gradle",
            "settings.gradle.kts",
            "libs.versions.toml"
        ]
    );
}

#[test]
fn dotnet_fixtures_match_baseline_findings_and_unclassified() {
    let rules = dotnet_rules();
    for (fixture, expected) in [
        (
            "positive",
            vec![
                (
                    "dotnet.runtime.end-of-support-3.1".to_owned(),
                    "app/App.csproj".to_owned(),
                    5,
                ),
                (
                    "dotnet.package.windowsazure-storage.deprecated".to_owned(),
                    "app/App.csproj".to_owned(),
                    10,
                ),
                (
                    "dotnet.runtime.end-of-support-6.0".to_owned(),
                    "central/Directory.Build.props".to_owned(),
                    4,
                ),
                (
                    "dotnet.package.windowsazure-storage.deprecated".to_owned(),
                    "central/Directory.Packages.props".to_owned(),
                    4,
                ),
                (
                    "dotnet.runtime.end-of-support-3.1".to_owned(),
                    "global.json".to_owned(),
                    3,
                ),
                (
                    "dotnet.runtime.end-of-support-6.0".to_owned(),
                    "lib/Lib.fsproj".to_owned(),
                    4,
                ),
                (
                    "dotnet.runtime.end-of-support-8.0".to_owned(),
                    "lib/Lib.fsproj".to_owned(),
                    4,
                ),
                (
                    "dotnet.runtime.end-of-support-5.0".to_owned(),
                    "lib/Win.vbproj".to_owned(),
                    4,
                ),
            ],
        ),
        (
            "zero",
            vec![
                (
                    "dotnet.runtime.end-of-support-10.0".to_owned(),
                    "global.json".to_owned(),
                    3,
                ),
                (
                    "dotnet.runtime.end-of-support-10.0".to_owned(),
                    "Zero.csproj".to_owned(),
                    4,
                ),
            ],
        ),
        (
            "negative",
            vec![(
                "dotnet.runtime.end-of-support-10.0".to_owned(),
                "Targets.csproj".to_owned(),
                4,
            )],
        ),
        ("malformed", vec![]),
    ] {
        let repo = TempRepo::fixture(
            &format!("dotnet-fixture-{fixture}"),
            &format!("tests/fixtures/dotnet/{fixture}"),
        );
        let first = dotnet_analyze(&context(repo.path()), &rules, &empty_boundary()).unwrap();
        let second = dotnet_analyze(&context(repo.path()), &rules, &empty_boundary()).unwrap();
        assert_eq!(triplets(&first), expected, "{fixture}");
        assert_detector_conformance(repo.path(), &first);
        assert_deterministic_analysis(&first, &second);
        if fixture == "negative" {
            assert_eq!(
                first
                    .unclassified
                    .iter()
                    .map(|item| (
                        item.location.path.clone(),
                        item.location.line.unwrap_or(0.0) as u64,
                        item.reference.clone()
                    ))
                    .collect::<Vec<_>>(),
                vec![
                    ("Dynamic.csproj".to_owned(), 5, "$(Tfm)".to_owned()),
                    (
                        "Dynamic.csproj".to_owned(),
                        11,
                        "$(StorageVersion)".to_owned()
                    ),
                    ("Dynamic.csproj".to_owned(), 12, "5.*".to_owned()),
                    ("Targets.csproj".to_owned(), 4, "net48".to_owned()),
                ]
            );
        }
    }
}

#[test]
fn dotnet_target_versions_and_injected_rules_match_the_baseline() {
    assert_eq!(
        target_version("netcoreapp3.1"),
        json!({"kind": "version", "version": "3.1.0"})
    );
    assert_eq!(
        target_version("net6.0"),
        json!({"kind": "version", "version": "6.0.0"})
    );
    assert_eq!(
        target_version("net5.0-windows10.0.19041"),
        json!({"kind": "version", "version": "5.0.0"})
    );
    assert_eq!(
        target_version("NET8.0"),
        json!({"kind": "version", "version": "8.0.0"})
    );
    assert_eq!(target_version("netstandard2.0"), json!({"kind": "ignored"}));
    assert_eq!(
        target_version("netcoreapp٣.١"),
        json!({"kind": "unclassified", "reason": "this is not a .NET release moniker Offing judges"})
    );
    let unicode_project = TempRepo::with_files(
        "dotnet-unicode-project",
        &[(
            "x.f\u{017f}proj",
            "<Project><PropertyGroup><TargetFramework>net6.0</TargetFramework></PropertyGroup></Project>",
        )],
    );
    assert!(dotnet_files(unicode_project.path()).unwrap().is_empty());
    for moniker in [
        "net48",
        "net472",
        "net461-windows",
        "$(Tfm)",
        "uap10.0",
        "monoandroid13.0",
        "net4.0",
    ] {
        assert_eq!(target_version(moniker)["kind"], "unclassified", "{moniker}");
    }

    let rules = dotnet_rules();
    let repo = TempRepo::with_files(
        "dotnet-invalid-sdk",
        &[
            ("a/global.json", "{ \"sdk\": { \"version\": \"latest\" } }"),
            (
                "b/global.json",
                "{ \"sdk\": { \"version\": \"10.0.100\" } }",
            ),
            ("c/global.json", "{ \"sdk\": { \"version\": \"6.0.400\" } }"),
            ("d/global.json", "{ \"sdk\": {} }"),
        ],
    );
    let analysis = dotnet_analyze(&context(repo.path()), &rules, &empty_boundary()).unwrap();
    assert_eq!(
        analysis
            .findings
            .iter()
            .map(|finding| (
                finding.rule_id.clone(),
                format!("{:?}", finding.severity),
                finding.location.path.clone()
            ))
            .collect::<Vec<_>>(),
        vec![
            (
                "dotnet.runtime.end-of-support-10.0".to_owned(),
                "Low".to_owned(),
                "b/global.json".to_owned()
            ),
            (
                "dotnet.runtime.end-of-support-6.0".to_owned(),
                "High".to_owned(),
                "c/global.json".to_owned()
            ),
        ]
    );
    assert_eq!(
        analysis
            .unclassified
            .iter()
            .map(|item| item.location.path.as_str())
            .collect::<Vec<_>>(),
        ["a/global.json"]
    );

    let project = |items: &str| -> String {
        format!("<Project Sdk=\"Microsoft.NET.Sdk\"><ItemGroup>\n{items}\n</ItemGroup></Project>")
    };
    let repo = TempRepo::with_files(
        "dotnet-unclassified-package",
        &[
            (
                "a/A.csproj",
                &project(
                    "<PackageReference Include=\"windowsazure.storage\" Version=\"$(V)\" />\n<PackageReference Include=\"WindowsAzure.Storage\" Version=\"9.*\" />\n<PackageReference Include=\"WindowsAzure.Storage\" Version=\"[9.0,10.0)\" />\n<PackageReference Include=\"WindowsAzure.Storage\" />",
                ),
            ),
            (
                "b/B.csproj",
                &project("<PackageReference Include=\"WindowsAzure.Storage\" />"),
            ),
            (
                "b/Directory.Build.props",
                "<Project><PropertyGroup><ManagePackageVersionsCentrally>true</ManagePackageVersionsCentrally></PropertyGroup></Project>",
            ),
        ],
    );
    let analysis = dotnet_analyze(&context(repo.path()), &rules, &empty_boundary()).unwrap();
    assert!(analysis.findings.is_empty());
    assert_eq!(
        analysis
            .unclassified
            .iter()
            .map(|item| (
                item.location.path.clone(),
                item.location.line.unwrap_or(0.0) as u64,
                item.reference.clone()
            ))
            .collect::<Vec<_>>(),
        vec![
            ("a/A.csproj".to_owned(), 2, "$(V)".to_owned()),
            ("a/A.csproj".to_owned(), 3, "9.*".to_owned()),
            ("a/A.csproj".to_owned(), 4, "[9.0,10.0)".to_owned()),
            (
                "a/A.csproj".to_owned(),
                5,
                "WindowsAzure.Storage".to_owned()
            ),
        ]
    );

    let removed = json!({
        "id": "dotnet.package.example.removed",
        "ecosystem": "dotnet",
        "purl": "pkg:nuget/Example.Package",
        "vers": "vers:nuget/1.0.0|1.0.1",
        "event": "removed",
        "title": "Two versions of Example.Package were withdrawn",
        "summary": "The publisher withdrew these versions.",
        "severity": "medium",
        "replacement": "A later version of Example.Package",
        "sources": [{"title": "Example.Package", "url": "https://www.nuget.org/packages/Example.Package"}],
        "provenance": {"observedAt": "2026-10-18", "reviewedAt": "2026-10-18", "reviewer": "test", "method": "manual"}
    });
    let lock = |kind: &str, version: &str| -> String {
        serde_json::to_string_pretty(&json!({
            "version": 1,
            "dependencies": {"net8.0": {"Example.Package": {"type": kind, "resolved": version}}}
        }))
        .unwrap()
    };
    let hit = TempRepo::with_files(
        "dotnet-lock-hit",
        &[("packages.lock.json", &lock("Direct", "1.0.1"))],
    );
    let analysis = dotnet_analyze(
        &context(hit.path()),
        std::slice::from_ref(&removed),
        &empty_boundary(),
    )
    .unwrap();
    assert_eq!(
        analysis
            .findings
            .iter()
            .map(|finding| (
                finding.location.path.clone(),
                finding.location.line.unwrap_or(0.0) as u64
            ))
            .collect::<Vec<_>>(),
        vec![("packages.lock.json".to_owned(), 7)]
    );
    assert!(
        analysis.findings[0]
            .summary
            .contains("packages.lock.json resolves Example.Package 1.0.1")
    );
    for (kind, version) in [("Transitive", "1.0.1"), ("Direct", "1.0.2")] {
        let repo = TempRepo::with_files(
            "dotnet-lock-miss",
            &[("packages.lock.json", &lock(kind, version))],
        );
        assert!(
            dotnet_analyze(
                &context(repo.path()),
                std::slice::from_ref(&removed),
                &empty_boundary(),
            )
            .unwrap()
            .findings
            .is_empty()
        );
    }
}

#[test]
fn dotnet_skips_directories_symlinks_and_attaches_usages() {
    let project = "<Project><PropertyGroup><TargetFramework>net6.0</TargetFramework></PropertyGroup></Project>";
    let root = TempRepo::with_files(
        "dotnet-skip",
        &[
            ("src/App/App.csproj", project),
            ("src/App/bin/Debug/App.csproj", project),
            ("src/App/obj/App.csproj", project),
            ("vendor/x/X.csproj", project),
            ("tests/fixtures/old/Old.csproj", project),
        ],
    );
    #[cfg(unix)]
    let _ = std::os::unix::fs::symlink(
        format!("{}/src", root.path()),
        format!("{}/linked", root.path()),
    );
    let analysis =
        dotnet_analyze(&context(root.path()), &dotnet_rules(), &empty_boundary()).unwrap();
    assert_eq!(
        analysis
            .findings
            .iter()
            .map(|finding| finding.location.path.as_str())
            .collect::<Vec<_>>(),
        ["src/App/App.csproj"]
    );
    let duplicate = TempRepo::with_files(
        "dotnet-duplicate",
        &[(
            "A.csproj",
            "<Project><PropertyGroup><TargetFrameworks>net6.0;net6.0-windows</TargetFrameworks></PropertyGroup></Project>",
        )],
    );
    assert_eq!(
        dotnet_analyze(
            &context(duplicate.path()),
            &dotnet_rules(),
            &empty_boundary()
        )
        .unwrap()
        .findings
        .len(),
        1
    );
    let severity = TempRepo::with_files(
        "dotnet-severity",
        &[
            ("global.json", "{ \"sdk\": { \"version\": \"8.0.404\" } }"),
            (
                "A.csproj",
                "<Project><PropertyGroup><TargetFramework>net9.0</TargetFramework></PropertyGroup></Project>",
            ),
        ],
    );
    let analysis = dotnet_analyze(
        &context(severity.path()),
        &dotnet_rules(),
        &empty_boundary(),
    )
    .unwrap();
    assert_eq!(
        analysis
            .findings
            .iter()
            .map(|finding| (
                finding.rule_id.as_str(),
                format!("{:?}", finding.severity),
                finding.deadline.clone(),
                finding.location.path.as_str()
            ))
            .collect::<Vec<_>>(),
        vec![
            (
                "dotnet.runtime.end-of-support-9.0",
                "High".to_owned(),
                Some("2026-11-10".to_owned()),
                "A.csproj"
            ),
            (
                "dotnet.runtime.end-of-support-8.0",
                "High".to_owned(),
                Some("2026-11-10".to_owned()),
                "global.json"
            ),
        ]
    );

    let repo = TempRepo::with_files(
        "dotnet-usage",
        &[(
            "app/App.csproj",
            "<Project><ItemGroup><PackageReference Include=\"WindowsAzure.Storage\" Version=\"9.3.3\" /></ItemGroup></Project>",
        )],
    );
    let boundary = TestBoundary::new().with_usages(&[(
        "dotnet.package.windowsazure-storage.deprecated:app/App.csproj:1",
        vec![usage_json(
            "app/Program.cs",
            1.0,
            "csharp",
            "import",
            "Microsoft.WindowsAzure.Storage",
        )],
    )]);
    let analysis = dotnet_analyze(&context(repo.path()), &dotnet_rules(), &boundary).unwrap();
    assert_eq!(analysis.findings[0].usages.as_ref().unwrap().len(), 1);
    assert_eq!(
        analysis.findings[0].impact.as_ref().unwrap().level,
        offing::types::MigrationImpactLevel::Low
    );
    let deferred = TempRepo::fixture("dotnet-deferred", "tests/fixtures/dotnet/positive");
    assert!(dotnet_detector_analyze(&context(deferred.path())).is_ok());
}

#[test]
fn java_fixtures_injected_rules_and_deferred_boundary() {
    let rules = java_rules();
    let positive = TempRepo::fixture("java-positive", "tests/fixtures/java/positive");
    let analysis = java_analyze(&context(positive.path()), &rules, &empty_boundary()).unwrap();
    assert_eq!(
        triplets(&analysis),
        vec![
            (
                "java.maven.spring-boot.legacy-2x.end-of-support".to_owned(),
                "gradle-catalog/gradle/libs.versions.toml".to_owned(),
                5
            ),
            (
                "java.maven.org.hibernate.hibernate-entitymanager.relocated".to_owned(),
                "gradle-catalog/gradle/libs.versions.toml".to_owned(),
                6
            ),
            (
                "java.jdk.end-of-support-18-20".to_owned(),
                "gradle-groovy/build.gradle".to_owned(),
                8
            ),
            (
                "java.jdk.end-of-support-18-20".to_owned(),
                "gradle-groovy/build.gradle".to_owned(),
                10
            ),
            (
                "java.jdk.end-of-support-18-20".to_owned(),
                "gradle-groovy/build.gradle".to_owned(),
                11
            ),
            (
                "java.jdk.end-of-support-22-24".to_owned(),
                "gradle-kotlin/build.gradle.kts".to_owned(),
                8
            ),
            (
                "java.jdk.end-of-support-22-24".to_owned(),
                "gradle-kotlin/build.gradle.kts".to_owned(),
                10
            ),
            (
                "java.jdk.end-of-support-22-24".to_owned(),
                "maven/pom.xml".to_owned(),
                9
            ),
            (
                "java.jdk.end-of-support-18-20".to_owned(),
                "maven/pom.xml".to_owned(),
                10
            ),
            (
                "java.jdk.end-of-support-12-16".to_owned(),
                "maven/pom.xml".to_owned(),
                30
            ),
            (
                "java.jdk.end-of-support-12-16".to_owned(),
                "maven/pom.xml".to_owned(),
                31
            ),
            (
                "java.jdk.end-of-support-12-16".to_owned(),
                "pins/.java-version".to_owned(),
                1
            ),
            (
                "java.jdk.end-of-support-18-20".to_owned(),
                "pins/.sdkmanrc".to_owned(),
                2
            ),
            (
                "java.jdk.end-of-support-22-24".to_owned(),
                "pins/.tool-versions".to_owned(),
                2
            ),
            (
                "java.maven.spring-boot.legacy-2x.end-of-support".to_owned(),
                "spring-boot/pom.xml".to_owned(),
                11
            ),
            (
                "java.maven.spring-boot.legacy-3x.end-of-support".to_owned(),
                "spring-boot/pom.xml".to_owned(),
                16
            ),
            (
                "java.maven.spring-boot.legacy-3x.end-of-support".to_owned(),
                "spring-boot/pom.xml".to_owned(),
                21
            ),
        ]
    );
    assert_detector_conformance(positive.path(), &analysis);
    assert_eq!(analysis.unclassified[0].component, "pkg:generic/gradle");
    assert!(
        analysis.findings[2]
            .summary
            .contains("the JDK that builds the project")
    );
    assert_eq!(format!("{:?}", analysis.findings[3].severity), "Medium");
    let negative = TempRepo::fixture("java-negative", "tests/fixtures/java/negative");
    let analysis = java_analyze(&context(negative.path()), &rules, &empty_boundary()).unwrap();
    assert!(analysis.findings.is_empty());
    assert_eq!(
        analysis
            .unclassified
            .iter()
            .map(|item| (
                item.location.path.clone(),
                item.location.line.unwrap_or(0.0) as u64,
                item.reference.clone()
            ))
            .collect::<Vec<_>>(),
        vec![
            (
                "gradle/build.gradle".to_owned(),
                7,
                "libs.versions.java.get().toInteger()".to_owned()
            ),
            (
                "gradle/build.gradle".to_owned(),
                9,
                "JavaVersion.toVersion(javaVersion)".to_owned()
            ),
            (
                "gradle/build.gradle".to_owned(),
                14,
                "rootProject.ext.jdk".to_owned()
            ),
            ("maven/pom.xml".to_owned(), 12, "${jdk.version}".to_owned()),
            ("maven/pom.xml".to_owned(), 13, "${java.version}".to_owned()),
        ]
    );
    assert!(
        analysis
            .unclassified
            .iter()
            .all(|item| item.component == "java" && item.reason.contains("does not expand"))
    );
    for fixture in ["zero", "malformed"] {
        let repo = TempRepo::fixture(
            &format!("java-{fixture}"),
            &format!("tests/fixtures/java/{fixture}"),
        );
        assert!(
            java_analyze(&context(repo.path()), &rules, &empty_boundary())
                .unwrap()
                .findings
                .is_empty()
        );
    }

    let lts = TempRepo::with_files(
        "java-lts",
        &[
            (".java-version", "17\n"),
            ("a/.tool-versions", "java temurin-8.0.402+6\n"),
            ("b/.sdkmanrc", "java=21.0.1-tem\n"),
            ("c/.java-version", "1.7\n"),
            ("d/.java-version", "25\n"),
            ("e/.java-version", "11.0.22\n"),
        ],
    );
    assert!(
        java_analyze(&context(lts.path()), &rules, &empty_boundary())
            .unwrap()
            .findings
            .is_empty()
    );

    let moved = TempRepo::with_files(
        "java-moved",
        &[
            (
                "pom.xml",
                "<project><dependencies>\n<dependency><groupId>mysql</groupId><artifactId>mysql-connector-java</artifactId><version>8.0.33</version></dependency>\n<dependency><groupId>mysql</groupId><artifactId>mysql-connector-java</artifactId><version>8.0.28</version></dependency>\n</dependencies></project>",
            ),
            (
                "app/build.gradle.kts",
                "dependencies {\n    runtimeOnly(\"org.slf4j:slf4j-log4j12:2.0.17\")\n    runtimeOnly(\"org.slf4j:slf4j-log4j12:1.7.36\")\n}\n",
            ),
        ],
    );
    let boundary = TestBoundary::new().with_usages(&[(
        "java.maven.mysql.mysql-connector-java.relocated:pom.xml:2",
        vec![usage_json(
            "src/main/java/Db.java",
            1.0,
            "java",
            "import",
            "com.mysql",
        )],
    )]);
    let analysis = java_analyze(&context(moved.path()), &rules, &boundary).unwrap();
    assert_eq!(
        triplets(&analysis),
        vec![
            (
                "java.maven.org.slf4j.slf4j-log4j12.relocated".to_owned(),
                "app/build.gradle.kts".to_owned(),
                2
            ),
            (
                "java.maven.mysql.mysql-connector-java.relocated".to_owned(),
                "pom.xml".to_owned(),
                2
            ),
        ]
    );
    assert_eq!(
        analysis.findings[1].replacement.as_deref(),
        Some("com.mysql:mysql-connector-j")
    );
    assert_eq!(analysis.findings[1].usages.as_ref().unwrap().len(), 1);

    let skip = TempRepo::with_files(
        "java-skip",
        &[
            ("services/api/.java-version", "22\n"),
            ("node_modules/pkg/.java-version", "22\n"),
            ("build/.java-version", "22\n"),
            (".gradle/.java-version", "22\n"),
            ("tests/fixtures/old/.java-version", "22\n"),
        ],
    );
    #[cfg(unix)]
    let _ = std::os::unix::fs::symlink(
        format!("{}/services", skip.path()),
        format!("{}/linked", skip.path()),
    );
    assert_eq!(
        triplets(&java_analyze(&context(skip.path()), &rules, &empty_boundary()).unwrap()),
        vec![(
            "java.jdk.end-of-support-22-24".to_owned(),
            "services/api/.java-version".to_owned(),
            1
        )]
    );
    let too_large = TempRepo::with_files(
        "java-large",
        &[
            (
                "pom.xml",
                &format!(
                    "<project><!-- {} --><properties><java.version>22</java.version></properties></project>",
                    "x".repeat(1024 * 1024)
                ),
            ),
            ("a/b/c/d/e/f/g/h/i/.java-version", "22\n"),
            (".java-version", "22\n"),
        ],
    );
    assert_eq!(
        triplets(&java_analyze(&context(too_large.path()), &rules, &empty_boundary()).unwrap()),
        vec![(
            "java.jdk.end-of-support-22-24".to_owned(),
            ".java-version".to_owned(),
            1
        )]
    );
    let empty = TempRepo::with_files(
        "java-empty",
        &[("README.md", "hello\n"), ("package.json", "{}\n")],
    );
    assert!(
        java_analyze(&context(empty.path()), &rules, &empty_boundary())
            .unwrap()
            .findings
            .is_empty()
    );
    let catalog = TempRepo::with_files(
        "java-catalog-dep",
        &[(
            "gradle/libs.versions.toml",
            "[versions]\nmysqlVersion = \"8.0.33\"\n\n[libraries]\nmysql-connector = { group = \"mysql\", name = \"mysql-connector-java\", version.ref = \"mysqlVersion\" }\n",
        )],
    );
    assert_eq!(
        triplets(&java_analyze(&context(catalog.path()), &rules, &empty_boundary()).unwrap()),
        vec![(
            "java.maven.mysql.mysql-connector-java.relocated".to_owned(),
            "gradle/libs.versions.toml".to_owned(),
            5
        )]
    );
    let mise = TempRepo::with_files(
        "java-mise",
        &[("mise.toml", "[tools]\njava = \"latest\"\n")],
    );
    let analysis = java_analyze(&context(mise.path()), &rules, &empty_boundary()).unwrap();
    assert_eq!(analysis.unclassified.len(), 1);
    assert_eq!(analysis.unclassified[0].reference, "latest");
    assert_eq!(analysis.unclassified[0].component, "java");
    let mise_multiline = TempRepo::with_files(
        "java-mise-multiline",
        &[(
            "mise.toml",
            "[tools]\ndesc = \"\"\"a\u{2028}\"\"\"\njava = \"17\"\n",
        )],
    );
    let analysis =
        java_analyze(&context(mise_multiline.path()), &rules, &empty_boundary()).unwrap();
    assert!(analysis.findings.is_empty() && analysis.unclassified.is_empty());
    let mise_invalid = TempRepo::with_files(
        "java-mise-invalid",
        &[("mise.toml", "[tools]\njava = \"22\"\nx = 01\n")],
    );
    let analysis = java_analyze(&context(mise_invalid.path()), &rules, &empty_boundary()).unwrap();
    assert!(analysis.findings.is_empty() && analysis.unclassified.is_empty());
    let mise_quotes = TempRepo::with_files(
        "java-mise-quotes",
        &[(
            "mise.toml",
            "[tools]\nnote = \"\"\"a\"\"\"\"\njava = \"22\"\n",
        )],
    );
    let analysis = java_analyze(&context(mise_quotes.path()), &rules, &empty_boundary()).unwrap();
    assert_eq!(triplets(&analysis).len(), 1);
    assert_eq!(analysis.findings[0].location.line, Some(3.0));

    let positive_deferred = TempRepo::fixture("java-deferred", "tests/fixtures/java/positive");
    assert!(java_detector_analyze(&context(positive_deferred.path())).is_ok());
}

#[test]
fn ruby_fixtures_injected_rules_usage_and_deferred_boundary() {
    let rules = ruby_rules();
    let positive = TempRepo::fixture("ruby-positive", "tests/fixtures/ruby/positive");
    let analysis = ruby_analyze(&context(positive.path()), &rules, &empty_boundary()).unwrap();
    assert_eq!(
        triplets(&analysis),
        vec![
            (
                "ruby.runtime.eol-3.2".to_owned(),
                ".ruby-version".to_owned(),
                1
            ),
            (
                "ruby.runtime.eol-3.2".to_owned(),
                ".tool-versions".to_owned(),
                2
            ),
            ("ruby.runtime.eol-3.2".to_owned(), "Gemfile".to_owned(), 3),
            (
                "ruby.runtime.eol-3.2".to_owned(),
                "Gemfile.lock".to_owned(),
                15
            ),
        ]
    );
    assert_detector_conformance(positive.path(), &analysis);
    for fixture in ["negative", "zero", "malformed"] {
        let repo = TempRepo::fixture(
            &format!("ruby-{fixture}"),
            &format!("tests/fixtures/ruby/{fixture}"),
        );
        let analysis = ruby_analyze(&context(repo.path()), &rules, &empty_boundary()).unwrap();
        assert!(analysis.findings.is_empty(), "{fixture}");
        assert!(analysis.unclassified.is_empty(), "{fixture}");
    }
    for (fixture, rule_id, severity, deadline) in [
        (
            "eol",
            "ruby.gem.rails-7.2.end-of-life",
            "High",
            "2026-08-09",
        ),
        (
            "scheduled",
            "ruby.gem.rails-8.0.scheduled-end-of-life",
            "Low",
            "2027-01-31",
        ),
        (
            "supported",
            "ruby.gem.rails-8.1.scheduled-end-of-life",
            "Low",
            "2027-10-10",
        ),
    ] {
        let repo = TempRepo::fixture(
            &format!("ruby-rails-{fixture}"),
            &format!("tests/fixtures/ruby/rails/{fixture}"),
        );
        let analysis = ruby_analyze(&context(repo.path()), &rules, &empty_boundary()).unwrap();
        assert_eq!(analysis.findings.len(), 1, "{fixture}");
        assert_eq!(analysis.findings[0].rule_id, rule_id, "{fixture}");
        assert_eq!(format!("{:?}", analysis.findings[0].severity), severity);
        assert_eq!(
            analysis.findings[0].deadline.as_deref(),
            Some(deadline),
            "{fixture}"
        );
    }

    let yanked = TempRepo::with_files(
        "ruby-yanked",
        &[(
            "Gemfile.lock",
            "GEM\n  remote: https://rubygems.org/\n  specs:\n    json (2.17.1.1)\n",
        )],
    );
    let boundary = TestBoundary::new()
        .with_usages(&[(
            "ruby.gem.json.yanked-2.17.1.1:Gemfile.lock:4",
            vec![usage_json(
                "lib/app.rb",
                1.0,
                "ruby",
                "import",
                "require \"json\"",
            )],
        )])
        .with_dynamic(vec![json!({
            "path": "lib/dynamic.rb",
            "line": 2,
            "column": 3,
            "reference": "require name",
            "reason": "the argument is not a string literal, so Offing does not attribute it to a gem"
        })]);
    let analysis = ruby_analyze(&context(yanked.path()), &rules, &boundary).unwrap();
    assert_eq!(analysis.findings.len(), 1);
    assert_eq!(
        analysis.findings[0].rule_id,
        "ruby.gem.json.yanked-2.17.1.1"
    );
    assert_eq!(analysis.findings[0].usages.as_ref().unwrap().len(), 1);
    assert_eq!(
        analysis.findings[0].impact.as_ref().unwrap().level,
        offing::types::MigrationImpactLevel::Low
    );
    assert_eq!(analysis.unclassified.len(), 1);
    assert_eq!(analysis.unclassified[0].component, "ruby");
    assert_eq!(analysis.unclassified[0].reference, "require name");
    assert_eq!(analysis.unclassified[0].location.path, "lib/dynamic.rb");
    assert_eq!(analysis.unclassified[0].location.line, Some(2.0));
    assert_eq!(analysis.unclassified[0].location.column, Some(3.0));

    let no_usage = TempRepo::with_files("ruby-no-usage", &[(".ruby-version", "ruby-3.2.2\n")]);
    let analysis = ruby_analyze(&context(no_usage.path()), &rules, &boundary).unwrap();
    assert_eq!(analysis.findings.len(), 1);
    assert!(analysis.unclassified.is_empty());
    assert_eq!(runtime_version("ruby-3.2.2p53"), "3.2.2");
    assert_eq!(runtime_version("3.2.2"), "3.2.2");
    assert_eq!(display_runtime_version("ruby-3.2.2p53"), "3.2.2p53");

    let abandoned = json!({
        "id": "ruby.gem.abandoned.eol",
        "ecosystem": "ruby",
        "purl": "pkg:gem/abandoned",
        "vers": "vers:gem/*",
        "event": "end-of-life",
        "title": "abandoned is end-of-life",
        "summary": "The gem is no longer maintained.",
        "severity": "high",
        "replacement": "A maintained gem",
        "sources": [{"title": "Example lifecycle", "url": "https://example.com/abandoned"}],
        "provenance": {"observedAt": "2026-10-18", "reviewedAt": "2026-10-18", "reviewer": "test", "method": "manual"}
    });
    let repo = TempRepo::with_files(
        "ruby-abandoned",
        &[(
            "Gemfile",
            "source \"https://rubygems.org\"\n\ngem \"abandoned\", \"~> 1.0\"\n",
        )],
    );
    let analysis = ruby_analyze(&context(repo.path()), &[abandoned], &empty_boundary()).unwrap();
    assert_eq!(
        triplets(&analysis),
        vec![("ruby.gem.abandoned.eol".to_owned(), "Gemfile".to_owned(), 3)]
    );
    assert!(
        analysis.findings[0]
            .summary
            .contains("Gemfile declares abandoned ~> 1.0.")
    );

    let base = ruby_rules()
        .into_iter()
        .find(|rule| rule["id"] == "ruby.runtime.eol-3.2")
        .unwrap();
    let mut malformed = base.clone();
    malformed["id"] = json!("ruby.runtime.malformed");
    malformed["vers"] = json!("vers:gem/not-a-version");
    let repo = TempRepo::with_files("ruby-malformed-rule", &[(".ruby-version", "3.2.2\n")]);
    let analysis =
        ruby_analyze(&context(repo.path()), &[malformed, base], &empty_boundary()).unwrap();
    assert_eq!(
        analysis
            .findings
            .iter()
            .map(|finding| finding.rule_id.as_str())
            .collect::<Vec<_>>(),
        ["ruby.runtime.eol-3.2"]
    );
    let empty = TempRepo::with_files("ruby-empty", &[("README.md", "x\n")]);
    let analysis = ruby_analyze(&context(empty.path()), &rules, &empty_boundary()).unwrap();
    assert!(analysis.findings.is_empty() && analysis.unclassified.is_empty());
    let mise = TempRepo::with_files(
        "ruby-mise",
        &[
            ("mise.toml", "[tools]\nruby = \"3.2.2\"\n"),
            (
                "Gemfile.lock",
                "GEM\n  remote: https://rubygems.org/\n  specs:\n    json (2.17.1.1)\n",
            ),
        ],
    );
    let analysis = ruby_detector_analyze(&context(mise.path())).unwrap();
    assert!(
        analysis
            .findings
            .iter()
            .any(|finding| finding.rule_id == "ruby.runtime.eol-3.2")
    );
    let mise_multiline = TempRepo::with_files(
        "ruby-mise-multiline",
        &[(
            "mise.toml",
            "[tools]\ndesc = \"\"\"a\u{2028}\"\"\"\nruby = \"3.2.2\"\n",
        )],
    );
    let analysis =
        ruby_analyze(&context(mise_multiline.path()), &rules, &empty_boundary()).unwrap();
    assert!(analysis.findings.is_empty() && analysis.unclassified.is_empty());
    let mise_invalid = TempRepo::with_files(
        "ruby-mise-invalid",
        &[("mise.toml", "[tools]\nruby = \"3.2.2\"\nx = 01\n")],
    );
    let analysis = ruby_analyze(&context(mise_invalid.path()), &rules, &empty_boundary()).unwrap();
    assert!(analysis.findings.is_empty() && analysis.unclassified.is_empty());
    let mise_quotes = TempRepo::with_files(
        "ruby-mise-quotes",
        &[(
            "mise.toml",
            "[tools]\nnote = \"\"\"a\"\"\"\"\nruby = \"3.2.2\"\n",
        )],
    );
    let analysis = ruby_analyze(&context(mise_quotes.path()), &rules, &empty_boundary()).unwrap();
    assert_eq!(triplets(&analysis).len(), 1);
    assert_eq!(analysis.findings[0].location.line, Some(3.0));
    let rails_eol = TempRepo::fixture("ruby-deferred-usage", "tests/fixtures/ruby/rails/eol");
    let deferred_finding = ruby_detector_analyze(&context(rails_eol.path()));
    assert!(deferred_finding.is_ok());

    let inputs: DetectorInputs =
        serde_json::from_value(offing::port::detectors::ruby::index::ruby_detector_inputs())
            .unwrap();
    assert!(
        inputs
            .file_names
            .unwrap()
            .contains(&"Gemfile.lock".to_owned())
    );
}

#[test]
fn java_default_path_order_places_z_before_ohm_sign() {
    let ohm = "\u{2126}";
    let ohm_java = format!("{ohm}/.java-version");
    let repo = TempRepo::with_files(
        "order-ohm-java",
        &[("z/.java-version", "16\n"), (&ohm_java, "16\n")],
    );
    let analysis = java_detector_analyze(&context(repo.path())).unwrap();
    assert_eq!(
        triplets(&analysis),
        vec![
            (
                "java.jdk.end-of-support-12-16".to_owned(),
                "z/.java-version".to_owned(),
                1
            ),
            ("java.jdk.end-of-support-12-16".to_owned(), ohm_java, 1),
        ]
    );
}

#[test]
fn dotnet_default_path_order_places_z_before_ohm_sign() {
    let ohm = "\u{2126}";
    let ohm_global = format!("{ohm}/global.json");
    let global = r#"{"sdk":{"version":"3.1.426"}}"#;
    let repo = TempRepo::with_files(
        "order-ohm-dotnet",
        &[("z/global.json", global), (&ohm_global, global)],
    );
    let analysis = dotnet_detector_analyze(&context(repo.path())).unwrap();
    assert_eq!(
        triplets(&analysis),
        vec![
            (
                "dotnet.runtime.end-of-support-3.1".to_owned(),
                "z/global.json".to_owned(),
                1
            ),
            (
                "dotnet.runtime.end-of-support-3.1".to_owned(),
                ohm_global,
                1
            ),
        ]
    );
}

#[test]
fn java_default_path_order_places_halfwidth_katakana_before_cjk() {
    let repo = TempRepo::with_files(
        "order-katakana-java",
        &[("ｱ/.java-version", "16\n"), ("中文/.java-version", "16\n")],
    );
    let analysis = java_detector_analyze(&context(repo.path())).unwrap();
    assert_eq!(
        triplets(&analysis),
        vec![
            (
                "java.jdk.end-of-support-12-16".to_owned(),
                "ｱ/.java-version".to_owned(),
                1
            ),
            (
                "java.jdk.end-of-support-12-16".to_owned(),
                "中文/.java-version".to_owned(),
                1
            ),
        ]
    );
}

#[test]
fn dotnet_default_path_order_places_halfwidth_katakana_before_cjk() {
    let global = r#"{"sdk":{"version":"3.1.426"}}"#;
    let repo = TempRepo::with_files(
        "order-katakana-dotnet",
        &[("ｱ/global.json", global), ("中文/global.json", global)],
    );
    let analysis = dotnet_detector_analyze(&context(repo.path())).unwrap();
    assert_eq!(
        triplets(&analysis),
        vec![
            (
                "dotnet.runtime.end-of-support-3.1".to_owned(),
                "ｱ/global.json".to_owned(),
                1
            ),
            (
                "dotnet.runtime.end-of-support-3.1".to_owned(),
                "中文/global.json".to_owned(),
                1
            ),
        ]
    );
}

#[test]
fn java_default_path_order_places_prolonged_sound_mark_before_halfwidth_katakana() {
    let repo = TempRepo::with_files(
        "order-prolonged-java",
        &[("ｰ/.java-version", "16\n"), ("ｱ/.java-version", "16\n")],
    );
    let analysis = java_detector_analyze(&context(repo.path())).unwrap();
    assert_eq!(
        triplets(&analysis),
        vec![
            (
                "java.jdk.end-of-support-12-16".to_owned(),
                "ｰ/.java-version".to_owned(),
                1
            ),
            (
                "java.jdk.end-of-support-12-16".to_owned(),
                "ｱ/.java-version".to_owned(),
                1
            ),
        ]
    );
}

#[test]
fn dotnet_default_path_order_places_prolonged_sound_mark_before_halfwidth_katakana() {
    let global = r#"{"sdk":{"version":"3.1.426"}}"#;
    let repo = TempRepo::with_files(
        "order-prolonged-dotnet",
        &[("ｰ/global.json", global), ("ｱ/global.json", global)],
    );
    let analysis = dotnet_detector_analyze(&context(repo.path())).unwrap();
    assert_eq!(
        triplets(&analysis),
        vec![
            (
                "dotnet.runtime.end-of-support-3.1".to_owned(),
                "ｰ/global.json".to_owned(),
                1
            ),
            (
                "dotnet.runtime.end-of-support-3.1".to_owned(),
                "ｱ/global.json".to_owned(),
                1
            ),
        ]
    );
}

#[test]
fn java_default_path_order_places_iteration_mark_before_prolonged_sound_mark() {
    let repo = TempRepo::with_files(
        "order-iteration-java",
        &[("ゝ/.java-version", "16\n"), ("ｰ/.java-version", "16\n")],
    );
    let analysis = java_detector_analyze(&context(repo.path())).unwrap();
    assert_eq!(
        triplets(&analysis),
        vec![
            (
                "java.jdk.end-of-support-12-16".to_owned(),
                "ゝ/.java-version".to_owned(),
                1
            ),
            (
                "java.jdk.end-of-support-12-16".to_owned(),
                "ｰ/.java-version".to_owned(),
                1
            ),
        ]
    );
}

#[test]
fn dotnet_default_path_order_places_iteration_mark_before_prolonged_sound_mark() {
    let global = r#"{"sdk":{"version":"3.1.426"}}"#;
    let repo = TempRepo::with_files(
        "order-iteration-dotnet",
        &[("ゝ/global.json", global), ("ｰ/global.json", global)],
    );
    let analysis = dotnet_detector_analyze(&context(repo.path())).unwrap();
    assert_eq!(
        triplets(&analysis),
        vec![
            (
                "dotnet.runtime.end-of-support-3.1".to_owned(),
                "ゝ/global.json".to_owned(),
                1
            ),
            (
                "dotnet.runtime.end-of-support-3.1".to_owned(),
                "ｰ/global.json".to_owned(),
                1
            ),
        ]
    );
}

#[test]
fn java_default_path_order_places_ideographic_iteration_mark_before_hiragana_mark() {
    let repo = TempRepo::with_files(
        "order-repeat-java",
        &[("々/.java-version", "16\n"), ("ゝ/.java-version", "16\n")],
    );
    let analysis = java_detector_analyze(&context(repo.path())).unwrap();
    assert_eq!(
        triplets(&analysis),
        vec![
            (
                "java.jdk.end-of-support-12-16".to_owned(),
                "々/.java-version".to_owned(),
                1
            ),
            (
                "java.jdk.end-of-support-12-16".to_owned(),
                "ゝ/.java-version".to_owned(),
                1
            ),
        ]
    );
}

#[test]
fn dotnet_default_path_order_places_ideographic_iteration_mark_before_hiragana_mark() {
    let global = r#"{"sdk":{"version":"3.1.426"}}"#;
    let repo = TempRepo::with_files(
        "order-repeat-dotnet",
        &[("々/global.json", global), ("ゝ/global.json", global)],
    );
    let analysis = dotnet_detector_analyze(&context(repo.path())).unwrap();
    assert_eq!(
        triplets(&analysis),
        vec![
            (
                "dotnet.runtime.end-of-support-3.1".to_owned(),
                "々/global.json".to_owned(),
                1
            ),
            (
                "dotnet.runtime.end-of-support-3.1".to_owned(),
                "ゝ/global.json".to_owned(),
                1
            ),
        ]
    );
}

#[test]
fn gradle_corpus_fixtures_match_ts_detector_expectations() {
    // Detector order is the oracle's; tests/gradle-corpus.test.ts asserts the same tuples
    // after the scan engine sorts findings by id and references by key.
    let cases: &[GradleExpectation<'_>] = &[
        (
            "01-spring-boot-groovy",
            &[
                ("java.jdk.end-of-support-12-16", "build.gradle", 2),
                (
                    "java.maven.mysql.mysql-connector-java.relocated",
                    "build.gradle",
                    5,
                ),
            ],
            &[(
                "pkg:generic/gradle",
                "8.5",
                "gradle/wrapper/gradle-wrapper.properties",
                1,
            )],
            &[],
            &[],
        ),
        (
            "02-spring-boot-kotlin-catalog",
            &[
                ("java.jdk.end-of-support-12-16", "build.gradle.kts", 5),
                (
                    "java.maven.spring-boot.legacy-2x.end-of-support",
                    "build.gradle.kts",
                    8,
                ),
                (
                    "java.maven.spring-boot.legacy-2x.end-of-support",
                    "gradle/libs.versions.toml",
                    6,
                ),
            ],
            &[],
            &[],
            &[],
        ),
        (
            "03-android-compose-kotlin",
            &[],
            &[],
            &[(
                "android.target-sdk.existing.default-below-35",
                "build.gradle.kts",
                4,
            )],
            &[
                (
                    "pkg:generic/android/agp",
                    "8.5.2",
                    "gradle/libs.versions.toml",
                    2,
                ),
                (
                    "pkg:generic/android/agp",
                    "8.5.2",
                    "gradle/libs.versions.toml",
                    5,
                ),
                ("pkg:generic/android/agp", "8.5.2", "settings.gradle.kts", 2),
            ],
        ),
        (
            "04-android-legacy-groovy",
            &[],
            &[],
            &[
                (
                    "android.target-sdk.existing.default-below-35",
                    "build.gradle",
                    5,
                ),
                ("android.play-billing.version-5", "build.gradle", 10),
            ],
            &[],
        ),
        (
            "05-mise-and-tool-versions",
            &[
                ("java.jdk.end-of-support-22-24", ".tool-versions", 1),
                ("java.jdk.end-of-support-12-16", "mise.toml", 2),
            ],
            &[],
            &[],
            &[],
        ),
        ("06-lts-control-catalog", &[], &[], &[], &[]),
        (
            "07-multiline-subtable-catalog",
            &[
                (
                    "java.maven.org.slf4j.slf4j-log4j12.relocated",
                    "build.gradle",
                    2,
                ),
                (
                    "java.maven.org.slf4j.slf4j-log4j12.relocated",
                    "gradle/libs.versions.toml",
                    1,
                ),
            ],
            &[],
            &[],
            &[],
        ),
        ("08-false-positive-guards", &[], &[], &[], &[]),
        (
            "09-wrapper-and-dynamic",
            &[],
            &[
                ("java", "libs.versions.missing.get()", "build.gradle.kts", 2),
                (
                    "pkg:generic/gradle",
                    "7.6.4",
                    "gradle/wrapper/gradle-wrapper.properties",
                    1,
                ),
            ],
            &[],
            &[],
        ),
        (
            "10-android-billing-and-agp-catalog",
            &[],
            &[],
            &[
                (
                    "android.target-sdk.new-apps.default-below-36",
                    "build.gradle.kts",
                    4,
                ),
                ("android.play-billing.version-6", "build.gradle.kts", 8),
            ],
            &[
                (
                    "pkg:generic/android/agp",
                    "8.7.0",
                    "gradle/libs.versions.toml",
                    2,
                ),
                (
                    "pkg:generic/android/agp",
                    "8.7.0",
                    "gradle/libs.versions.toml",
                    4,
                ),
            ],
        ),
    ];
    for (name, java_findings, java_unclassified, android_findings, android_unclassified) in cases {
        let repo = TempRepo::fixture(
            &format!("gradle-corpus-{name}"),
            &format!("tests/fixtures/gradle/repos/{name}"),
        );
        let java = java_detector_analyze(&context(repo.path())).unwrap();
        assert_eq!(
            finding_refs(&java).as_slice(),
            *java_findings,
            "{name} java findings"
        );
        assert_eq!(
            unclassified_refs(&java).as_slice(),
            *java_unclassified,
            "{name} java unclassified"
        );
        let android = android_detector_analyze(&context(repo.path())).unwrap();
        assert_eq!(
            finding_refs(&android).as_slice(),
            *android_findings,
            "{name} android findings"
        );
        assert_eq!(
            unclassified_refs(&android).as_slice(),
            *android_unclassified,
            "{name} android unclassified"
        );
    }
}

#[test]
fn scala_fixtures_injected_rules_and_declaration_matching() {
    let rules = scala_rules();
    let positive = TempRepo::fixture("scala-positive", "tests/fixtures/scala/positive");
    let analysis = scala_analyze(&context(positive.path()), &rules).unwrap();
    assert_eq!(
        triplets(&analysis),
        vec![
            (
                "scala.runtime.eol-2.11".to_owned(),
                ".scala-version".to_owned(),
                1
            ),
            (
                "scala.runtime.eol-2.11".to_owned(),
                "build.sbt".to_owned(),
                7
            ),
            (
                "scala.sbt.eol-0.13".to_owned(),
                "project/build.properties".to_owned(),
                1
            ),
        ]
    );
    assert_detector_conformance(positive.path(), &analysis);
    for fixture in ["negative", "zero", "malformed"] {
        let repo = TempRepo::fixture(
            &format!("scala-{fixture}"),
            &format!("tests/fixtures/scala/{fixture}"),
        );
        assert!(
            scala_analyze(&context(repo.path()), &rules)
                .unwrap()
                .findings
                .is_empty()
        );
    }
    let constraint = TempRepo::with_files(
        "scala-constraint",
        &[("build.sbt", "scalaVersion := \"2.11\"\n")],
    );
    assert!(
        scala_analyze(&context(constraint.path()), &rules)
            .unwrap()
            .findings
            .is_empty()
    );
    let exact = TempRepo::with_files(
        "scala-exact",
        &[("build.sbt", "scalaVersion := \"2.11.12\"\n")],
    );
    assert_eq!(
        triplets(&scala_analyze(&context(exact.path()), &rules).unwrap()),
        vec![(
            "scala.runtime.eol-2.11".to_owned(),
            "build.sbt".to_owned(),
            1
        )]
    );
    let scala3 = TempRepo::with_files("scala3", &[(".scala-version", "3.1.3\n")]);
    assert_eq!(
        triplets(&scala_analyze(&context(scala3.path()), &rules).unwrap()),
        vec![(
            "scala.runtime.eos-3.0-3.2".to_owned(),
            ".scala-version".to_owned(),
            1
        )]
    );
    let bom = TempRepo::with_files(
        "scala-bom",
        &[("build.sbt", "\u{feff}scalaVersion := \"2.11.12\"\n")],
    );
    assert_eq!(
        triplets(&scala_analyze(&context(bom.path()), &rules).unwrap()),
        vec![(
            "scala.runtime.eol-2.11".to_owned(),
            "build.sbt".to_owned(),
            1
        )]
    );
    let outside = TempRepo::with_files(
        "scala-outside",
        &[("build.properties", "sbt.version=0.13.18\n")],
    );
    assert!(
        scala_analyze(&context(outside.path()), &rules)
            .unwrap()
            .findings
            .is_empty()
    );
    let injected = vec![json!({
        "id": "scala.runtime.example",
        "ecosystem": "scala",
        "purl": "pkg:generic/scala",
        "vers": "vers:semver/>=2.10.0|<2.11.0",
        "event": "end-of-life",
        "title": "Scala 2.10 example",
        "summary": "Example.",
        "severity": "high",
        "sources": [{"title": "Example", "url": "https://example.com/scala"}],
        "provenance": {"observedAt": "2026-10-27", "reviewedAt": "2026-10-27", "reviewer": "test", "method": "manual"}
    })];
    let repo = TempRepo::with_files(
        "scala-injected",
        &[
            (".scala-version", "2.10.7\n"),
            ("project/build.properties", "sbt.version=0.13.18\n"),
        ],
    );
    let analysis = scala_analyze(&context(repo.path()), &injected).unwrap();
    assert_eq!(
        analysis
            .findings
            .iter()
            .map(|finding| finding.rule_id.as_str())
            .collect::<Vec<_>>(),
        ["scala.runtime.example"]
    );
    let empty = TempRepo::with_files("scala-empty", &[("README.md", "empty\n")]);
    let analysis = scala_detector_analyze(&context(empty.path())).unwrap();
    assert!(analysis.findings.is_empty() && analysis.unclassified.is_empty());
}
