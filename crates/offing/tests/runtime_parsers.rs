use std::path::Path;

use offing::port::detectors::android::gradle_scan::{
    MAXIMUM_DECLARATIONS as ANDROID_MAX_DECLARATIONS, MAXIMUM_INPUT_BYTES as ANDROID_MAX_BYTES,
    MAXIMUM_LINE_LENGTH as ANDROID_MAX_LINE, blank_overlong_lines, is_literal_version, line_index,
    mask_gradle_source,
};
use offing::port::detectors::android::parse_build_gradle::parse_android_build_gradle;
use offing::port::detectors::android::parse_libs_versions_toml::parse_android_libs_versions_toml;
use offing::port::detectors::android::parse_settings_gradle::parse_android_settings_gradle;
use offing::port::detectors::dotnet::msbuild_xml::read_xml;
use offing::port::detectors::dotnet::parse_global_json::parse_global_json;
use offing::port::detectors::dotnet::parse_msbuild::parse_msbuild;
use offing::port::detectors::dotnet::parse_packages_lock::parse_packages_lock;
use offing::port::detectors::java::parse_catalog::{
    MAXIMUM_DECLARATIONS as CATALOG_MAX_DECLARATIONS, MAXIMUM_INPUT_BYTES as CATALOG_MAX_BYTES,
    MAXIMUM_LINE_LENGTH as CATALOG_MAX_LINE, parse_catalog,
};
use offing::port::detectors::java::parse_gradle::{
    MAXIMUM_DECLARATIONS as GRADLE_MAX_DECLARATIONS, MAXIMUM_INPUT_BYTES as GRADLE_MAX_BYTES,
    MAXIMUM_LINE_LENGTH as GRADLE_MAX_LINE, parse_gradle,
};
use offing::port::detectors::java::parse_pins::{
    MAXIMUM_INPUT_BYTES as PIN_MAX_BYTES, MAXIMUM_LINE_LENGTH as PIN_MAX_LINE, parse_java_version,
    parse_sdkmanrc, parse_tool_versions as parse_java_tool_versions,
};
use offing::port::detectors::java::parse_pom::{MAXIMUM_INPUT_BYTES as POM_MAX_BYTES, parse_pom};
use offing::port::detectors::java::parse_wrapper::{
    MAXIMUM_INPUT_BYTES as WRAPPER_MAX_BYTES, MAXIMUM_VALUE_LENGTH, parse_wrapper,
};
use offing::port::detectors::java::xml::{MAXIMUM_DEPTH, MAXIMUM_ELEMENTS, parse_xml};
use offing::port::detectors::ruby::parse_gemfile::parse_gemfile;
use offing::port::detectors::ruby::parse_gemfile_lock::parse_gemfile_lock;
use offing::port::detectors::ruby::parse_ruby_requirement::allowed_ruby_lines;
use offing::port::detectors::ruby::parse_ruby_runtime::{
    MAXIMUM_INPUT_BYTES as RUBY_MAX_BYTES, MAXIMUM_LINE_LENGTH as RUBY_MAX_LINE,
    parse_ruby_version, parse_tool_versions as parse_ruby_tool_versions,
};
use offing::port::detectors::scala::parse_build_properties::parse_build_properties;
use offing::port::detectors::scala::parse_build_sbt::parse_build_sbt;
use offing::port::detectors::scala::parse_scala_version::parse_scala_version;
use serde_json::json;

fn read_fixture(relative: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(relative);
    std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()))
}

fn values(text: &str) -> Vec<String> {
    parse_android_build_gradle(&format!("android {{\n{text}\n}}\n"))
        .into_iter()
        .map(|entry| {
            format!(
                "{}={}",
                entry["kind"].as_str().unwrap(),
                entry["value"].as_str().unwrap()
            )
        })
        .collect()
}

#[test]
fn android_mask_matches_the_baseline() {
    assert_eq!(mask_gradle_source("a // hi\nb").unwrap(), "a      \nb");
    assert_eq!(
        mask_gradle_source("a /* x\ny */ b").unwrap(),
        "a     \n     b"
    );
    assert_eq!(mask_gradle_source("a // tail").unwrap(), "a        ");
    assert_eq!(mask_gradle_source("x 'ab' y").unwrap(), "x      y");
    assert_eq!(mask_gradle_source("x \"a\\\"b\" y").unwrap(), "x        y");
    assert_eq!(
        mask_gradle_source("x \"\"\"a\nb\"\"\" y").unwrap(),
        "x     \n     y"
    );
    assert_eq!(mask_gradle_source("x '''q''' y").unwrap(), "x         y");
    assert_eq!(mask_gradle_source("a / b").unwrap(), "a / b");
    assert_eq!(mask_gradle_source("").unwrap(), "");
    for source in [
        "a /* open",
        "a \"\"\"open",
        "a 'open",
        "a 'open\nb'",
        "a 'x\\",
    ] {
        assert_eq!(mask_gradle_source(source), None, "{source}");
    }
    assert!(is_literal_version("8.5.2"));
    assert!(is_literal_version("8.5.2-rc1"));
    assert!(!is_literal_version("8.+"));
    assert_eq!(
        blank_overlong_lines(&format!("{}\nabc", "x".repeat(4097))),
        format!("{}\nabc", " ".repeat(4097))
    );
    let index = line_index("a\nbb\r\nccc");
    assert_eq!(index.line_at(0), 1);
    assert_eq!(index.line_at(2), 2);
    assert_eq!(index.line_length_at(3), 3);
    assert_eq!(index.line_at(7), 3);
}

#[test]
fn android_build_gradle_fixtures_and_edges() {
    for file in ["build.gradle.fixture", "build.gradle.kts.fixture"] {
        assert_eq!(
            parse_android_build_gradle(&read_fixture(&format!(
                "tests/fixtures/android/positive/{file}"
            ))),
            vec![
                json!({"kind": "compileSdk", "value": "34", "line": 7}),
                json!({"kind": "minSdk", "value": "21", "line": 11}),
                json!({"kind": "targetSdk", "value": "34", "line": 12}),
            ]
        );
        assert_eq!(
            parse_android_build_gradle(&read_fixture(&format!(
                "tests/fixtures/android/zero/{file}"
            ))),
            vec![
                json!({"kind": "compileSdk", "value": "35", "line": 7}),
                json!({"kind": "minSdk", "value": "24", "line": 11}),
                json!({"kind": "targetSdk", "value": "36", "line": 12}),
            ]
        );
        assert!(
            parse_android_build_gradle(&read_fixture(&format!(
                "tests/fixtures/android/negative/{file}"
            )))
            .is_empty()
        );
    }
    assert!(
        parse_android_build_gradle(&read_fixture(
            "tests/fixtures/android/malformed/build.gradle.kts.fixture"
        ))
        .is_empty()
    );
    assert_eq!(
        parse_android_build_gradle("android { compileSdk 34 }"),
        vec![json!({"kind": "compileSdk", "value": "34", "line": 1})]
    );
    assert_eq!(
        parse_android_build_gradle("android { compileSdk = 34 }"),
        vec![json!({"kind": "compileSdk", "value": "34", "line": 1})]
    );
    assert_eq!(
        parse_android_build_gradle("android {\n  defaultConfig { minSdk 21 }\n}"),
        vec![json!({"kind": "minSdk", "value": "21", "line": 2})]
    );
    assert_eq!(
        parse_android_build_gradle("android {\n  defaultConfig { minSdk = 21 }\n}"),
        vec![json!({"kind": "minSdk", "value": "21", "line": 2})]
    );
    assert!(parse_android_build_gradle(
        "android {\n  ext.minSdk = 21\n  foo.compileSdk = 34\n  bar.targetSdk 33\n  baz.buildToolsVersion \"34.0.0\"\n}"
    ).is_empty());
    assert_eq!(
        parse_android_build_gradle("android {\n  ext.minSdk = 21\n  minSdk = 22\n}"),
        vec![json!({"kind": "minSdk", "value": "22", "line": 3})]
    );
    assert_eq!(
        parse_android_build_gradle(
            "android {\n  compileSdk(34)\n  minSdk(21)\n  targetSdkVersion 33\n  compileSdkVersion = 34\n}"
        ),
        vec![
            json!({"kind": "compileSdk", "value": "34", "line": 2}),
            json!({"kind": "minSdk", "value": "21", "line": 3}),
            json!({"kind": "targetSdk", "value": "33", "line": 4}),
            json!({"kind": "compileSdk", "value": "34", "line": 5}),
        ]
    );
    assert_eq!(
        parse_android_build_gradle(
            "buildToolsVersion \"28.0.0\"\nandroid {\n  buildToolsVersion \"34.0.0\"\n  compileSdk = 34\n}"
        ),
        vec![
            json!({"kind": "buildToolsVersion", "value": "34.0.0", "line": 3}),
            json!({"kind": "compileSdk", "value": "34", "line": 4}),
        ]
    );
    assert_eq!(
        parse_android_build_gradle("android {\n  buildToolsVersion = \"35.0.0\"\n}"),
        vec![json!({"kind": "buildToolsVersion", "value": "35.0.0", "line": 2})]
    );
    let nested = [
        "minSdk 9",
        "android {",
        "  compileSdk 34",
        "  defaultConfig {",
        "    minSdk 21",
        "    targetSdk 34",
        "  }",
        "}",
        "targetSdk 8",
    ]
    .join("\n");
    assert_eq!(
        parse_android_build_gradle(&nested),
        vec![
            json!({"kind": "compileSdk", "value": "34", "line": 3}),
            json!({"kind": "minSdk", "value": "21", "line": 5}),
            json!({"kind": "targetSdk", "value": "34", "line": 6}),
        ]
    );
    assert_eq!(
        parse_android_build_gradle("android { compileSdk 34 }\nandroid {\n  minSdk = 21\n}"),
        vec![
            json!({"kind": "compileSdk", "value": "34", "line": 1}),
            json!({"kind": "minSdk", "value": "21", "line": 3}),
        ]
    );
    assert_eq!(
        parse_android_build_gradle("android {\r\n  compileSdk 34\r\n  minSdk = 21\r\n}"),
        vec![
            json!({"kind": "compileSdk", "value": "34", "line": 2}),
            json!({"kind": "minSdk", "value": "21", "line": 3}),
        ]
    );
    assert_eq!(
        parse_android_build_gradle(
            "android {\n  def label = \"say \\\"hi\\\"\"\n  compileSdk 34\n}"
        ),
        vec![json!({"kind": "compileSdk", "value": "34", "line": 3})]
    );
    assert_eq!(
        parse_android_build_gradle(
            "android {\n  targetSdk = \"$target\"\n  minSdk \"${min}\"\n  compileSdk 34\n}"
        ),
        vec![json!({"kind": "compileSdk", "value": "34", "line": 4})]
    );
    assert_eq!(
        parse_android_build_gradle("android {\n  compileSdk 34 // old\n  minSdk = 21 /* x */\n}"),
        vec![
            json!({"kind": "compileSdk", "value": "34", "line": 2}),
            json!({"kind": "minSdk", "value": "21", "line": 3}),
        ]
    );
    for junk in [
        "",
        "\0",
        "android {",
        "android {\n  compileSdk =\n}",
        "plugins { id 'x' }",
    ] {
        assert!(parse_android_build_gradle(junk).is_empty(), "{junk:?}");
    }
    assert!(parse_android_build_gradle(&"x".repeat(ANDROID_MAX_BYTES + 1)).is_empty());
    assert!(
        parse_android_build_gradle(&format!(
            "android {{\n  compileSdk {}\n}}",
            "9".repeat(ANDROID_MAX_LINE)
        ))
        .is_empty()
    );
    let many = format!(
        "android {{\n{}}}",
        (0..ANDROID_MAX_DECLARATIONS + 10)
            .map(|i| format!("  compileSdk {i}\n"))
            .collect::<String>()
    );
    assert_eq!(
        parse_android_build_gradle(&many).len(),
        ANDROID_MAX_DECLARATIONS
    );
    assert_eq!(values("compileSdk 34"), vec!["compileSdk=34"]);
    assert_eq!(values("minSdk = 21"), vec!["minSdk=21"]);
    assert_eq!(values("targetSdk \"33\""), vec!["targetSdk=33"]);
    assert_eq!(values("compileSdk = '31';"), vec!["compileSdk=31"]);
    assert_eq!(values("minSdk 24 // comment"), vec!["minSdk=24"]);
    assert_eq!(values("minSdk 24 /* c */"), vec!["minSdk=24"]);
    assert_eq!(values("compileSdk(34)"), vec!["compileSdk=34"]);
    assert!(values("compileSdk \"٣٤\"").is_empty());
    assert_eq!(
        values("buildToolsVersion(\"34.0.0\")"),
        vec!["buildToolsVersion=34.0.0"]
    );
    assert_eq!(values("compileSdkVersion 34"), vec!["compileSdk=34"]);
    assert_eq!(values("targetSdkVersion = 33"), vec!["targetSdk=33"]);
    for body in [
        "compileSdk",
        "compileSdk ;",
        "compileSdk = // c",
        "compileSdk abc",
        "compileSdk 34abc",
        "compileSdk \"3$4\"",
        "compileSdk \"x\"",
        "compileSdk \"3\n4\"",
        "buildToolsVersion 34",
        "buildToolsVersion \"34.0.0",
        "buildToolsVersion \"$v\"",
        "buildToolsVersion \"a.b\"",
    ] {
        assert!(values(body).is_empty(), "{body:?}");
    }
    assert_eq!(
        values("buildToolsVersion \"3.\\0\""),
        vec!["buildToolsVersion=3.0"]
    );
}

#[test]
fn android_settings_gradle_fixtures_and_edges() {
    assert_eq!(
        parse_android_settings_gradle(&read_fixture(
            "tests/fixtures/android/positive/settings.gradle.kts"
        )),
        vec![
            json!({"kind": "agp", "value": "8.5.2", "line": 10}),
            json!({"kind": "kotlin-android", "value": "1.9.24", "line": 11}),
        ]
    );
    assert_eq!(
        parse_android_settings_gradle(&read_fixture(
            "tests/fixtures/android/zero/settings.gradle.kts"
        )),
        vec![
            json!({"kind": "agp", "value": "8.7.0", "line": 10}),
            json!({"kind": "kotlin-android", "value": "2.0.21", "line": 11}),
        ]
    );
    assert!(
        parse_android_settings_gradle(&read_fixture(
            "tests/fixtures/android/negative/settings.gradle"
        ))
        .is_empty()
    );
    let pins = |source: &str| -> Vec<String> {
        parse_android_settings_gradle(source)
            .into_iter()
            .map(|entry| {
                format!(
                    "{}={}@{}",
                    entry["kind"].as_str().unwrap(),
                    entry["value"].as_str().unwrap(),
                    entry["line"].as_u64().unwrap()
                )
            })
            .collect()
    };
    assert_eq!(
        pins("id(\"com.android.application\") version \"8.1.0\""),
        vec!["agp=8.1.0@1"]
    );
    assert_eq!(
        pins("id 'com.android.library' version '8.2.1'"),
        vec!["agp=8.2.1@1"]
    );
    assert_eq!(
        pins("id(\"org.jetbrains.kotlin.android\") version(\"1.9.20\")"),
        vec!["kotlin-android=1.9.20@1"]
    );
    assert_eq!(
        pins("id\n  \"com.android.application\"\n  version\n  \"8.0.0\""),
        vec!["agp=8.0.0@1"]
    );
    for source in [
        "id(\"other.plugin\") version \"1.0\"",
        "id(\"com.android.application\") version agpVersion",
        "id(\"com.android.application\") version \"8.+\"",
        "id(\"com.android.application\") version \"$v\"",
        "id(\"com.android.application\")",
        "id(\"com.android.application\") versionX \"8.0.0\"",
        "id(\"com.android.application\") version1 \"8.0.0\"",
        "id(\"com.android.application\").version(\"8.0.0\")",
        "id com.android.application version '8.0.0'",
        "id(\"com.android.application) version \"8.0.0\"",
    ] {
        assert!(pins(source).is_empty(), "{source}");
    }
    assert!(
        pins(&format!(
            "id{}\"com.android.application\" version \"8.0.0\"",
            " ".repeat(300)
        ))
        .is_empty()
    );
    assert!(pins("// id(\"com.android.application\") version \"8.0.0\"").is_empty());
    assert!(
        pins("val s = \"id(\\\"com.android.application\\\") version \\\"8.0.0\\\"\"").is_empty()
    );
    let many = (0..ANDROID_MAX_DECLARATIONS + 5)
        .map(|i| format!("id(\"com.android.application\") version \"{i}.0.0\""))
        .collect::<Vec<_>>()
        .join("\n");
    assert_eq!(
        parse_android_settings_gradle(&many).len(),
        ANDROID_MAX_DECLARATIONS
    );
    let blank_lines = format!("id 'com.android.application'{}", "\n".repeat(100_000));
    let long_spaces = format!("id 'com.android.application'{}", " ".repeat(80_000));
    assert!(parse_android_settings_gradle(&blank_lines).is_empty());
    assert!(parse_android_settings_gradle(&long_spaces).is_empty());
    assert!(parse_android_settings_gradle(&"x".repeat(ANDROID_MAX_BYTES + 1)).is_empty());
}

#[test]
fn android_libs_versions_toml_fixtures_and_edges() {
    assert_eq!(
        parse_android_libs_versions_toml(&read_fixture(
            "tests/fixtures/android/positive/libs.versions.toml"
        )),
        vec![
            json!({"kind": "agp", "value": "8.5.2", "line": 2}),
            json!({"kind": "kotlin", "value": "1.9.24", "line": 3}),
            json!({"kind": "agp", "value": "8.5.2", "line": 10}),
        ]
    );
    assert_eq!(
        parse_android_libs_versions_toml(&read_fixture(
            "tests/fixtures/android/zero/libs.versions.toml"
        )),
        vec![
            json!({"kind": "agp", "value": "8.7.0", "line": 2}),
            json!({"kind": "kotlin", "value": "2.0.21", "line": 3}),
            json!({"kind": "agp", "value": "8.7.0", "line": 10}),
        ]
    );
    assert!(
        parse_android_libs_versions_toml(&read_fixture(
            "tests/fixtures/android/negative/libs.versions.toml"
        ))
        .is_empty()
    );
    assert!(
        parse_android_libs_versions_toml(&read_fixture(
            "tests/fixtures/android/malformed/libs.versions.toml"
        ))
        .is_empty()
    );
    let pins = |source: &str| -> Vec<String> {
        parse_android_libs_versions_toml(source)
            .into_iter()
            .map(|entry| {
                format!(
                    "{}={}@{}",
                    entry["kind"].as_str().unwrap(),
                    entry["value"].as_str().unwrap(),
                    entry["line"].as_u64().unwrap()
                )
            })
            .collect()
    };
    assert_eq!(
        pins("[versions]\nagp = \"8.1.0\"\nkotlin = '1.9.0' # c\nother = \"1\"\n"),
        vec!["agp=8.1.0@2", "kotlin=1.9.0@3"]
    );
    assert!(
        pins("[plugins]\nagp = \"8.1.0\"\n[versions]\n[[bundles]]\nkotlin = \"1.9.0\"\n")
            .is_empty()
    );
    assert_eq!(
        pins("[versions]\r\nagp = \"8.1.0\"\r\n"),
        vec!["agp=8.1.0@2"]
    );
    assert!(pins("[versions]\nagp = \"8.+\"\nkotlin = \"\"\n").is_empty());
    assert!(pins("[versions]\nagp = \"٨.١.٠\"\n").is_empty());
    assert_eq!(
        pins("\u{feff}[versions]\nagp = \"8.5.2\"\n"),
        vec!["agp=8.5.2@2"]
    );
    assert!(pins("\u{0085}[versions]\nagp = \"8.5.2\"\n").is_empty());
    assert!(pins("[versions]\nagp = \"$x\"\n").is_empty());
    assert!(pins("[versions]\nagp = 8\n").is_empty());
    assert!(pins("[versions]\nagp = \"8.1.0\n").is_empty());
    assert!(pins("[versions]\nagp = \"\"\"8.1.0\"\"\"\n").is_empty());
    assert_eq!(
        pins("[versions]\nagp = \"8.1.0\" # \"\n"),
        vec!["agp=8.1.0@2"]
    );
    assert_eq!(
        pins(&format!(
            "[versions]\n#{}\nagp = \"8.1.0\"\n",
            "x".repeat(5000)
        )),
        vec!["agp=8.1.0@3"]
    );
    let many = format!(
        "[versions]\n{}",
        "agp = \"1\"\n".repeat(ANDROID_MAX_DECLARATIONS + 5)
    );
    assert_eq!(
        parse_android_libs_versions_toml(&many).len(),
        ANDROID_MAX_DECLARATIONS
    );
}

#[test]
fn dotnet_parsers_match_the_baseline() {
    for (path, expected) in [
        (
            "tests/fixtures/dotnet/positive/global.json",
            vec![json!({"value": "3.1.426", "line": 3})],
        ),
        (
            "tests/fixtures/dotnet/zero/global.json",
            vec![json!({"value": "10.0.100", "line": 3})],
        ),
        ("tests/fixtures/dotnet/negative/global.json", vec![]),
        ("tests/fixtures/dotnet/malformed/global.json", vec![]),
    ] {
        assert_eq!(parse_global_json(&read_fixture(path)).unwrap(), expected);
    }
    assert!(parse_global_json("").unwrap().is_empty());
    assert!(
        parse_global_json("{ \"sdk\": { \"version\": 6 } }")
            .unwrap()
            .is_empty()
    );
    assert_eq!(
        parse_global_json("// pinned\n{\n  /* sdk */ \"sdk\": { \"version\": \"6.0.100\" }\n}")
            .unwrap(),
        vec![json!({"value": "6.0.100", "line": 3})]
    );
    assert_eq!(
        parse_global_json("\u{feff}{\"sdk\":{\"version\":\"6.0.100\"}}").unwrap(),
        vec![json!({"value": "6.0.100", "line": 1})]
    );
    assert_eq!(
        parse_global_json("{\"sdk\":{\"version\":\"\u{0085}6.0.100\"}}").unwrap(),
        vec![json!({"value": "\u{0085}6.0.100", "line": 1})]
    );
    assert_eq!(
        serde_json::to_value(parse_msbuild(
            "<Project><ItemGroup><PackageReference\u{feff}Include=\"A\"\u{feff}Version=\"1.0.0\" /></ItemGroup></Project>",
        ))
        .unwrap()["packages"],
        json!([{"kind": "reference", "name": "A", "version": "1.0.0", "line": 1}])
    );

    let emoji = format!(
        "<Project a=\"{}\"><PropertyGroup><TargetFramework>net6.0</TargetFramework></PropertyGroup></Project>",
        "😀".repeat(3000)
    );
    assert!(read_xml(&emoji).is_none());
    assert_eq!(
        serde_json::to_value(parse_msbuild(&emoji)).unwrap(),
        json!({"targets": [], "packages": [], "centralPackageManagement": false})
    );
    let app = serde_json::to_value(parse_msbuild(&read_fixture(
        "tests/fixtures/dotnet/positive/app/App.csproj.fixture",
    )))
    .unwrap();
    assert_eq!(
        app["targets"],
        json!([{"value": "netcoreapp3.1", "line": 5}])
    );
    assert_eq!(
        app["packages"],
        json!([
            {"kind": "reference", "name": "WindowsAzure.Storage", "version": "9.3.3", "line": 10},
            {"kind": "reference", "name": "Newtonsoft.Json", "version": "13.0.3", "line": 11},
            {"kind": "reference", "name": "Microsoft.Extensions.Logging", "version": "5.2.0", "line": 13}
        ])
    );
    let lib = serde_json::to_value(parse_msbuild(&read_fixture(
        "tests/fixtures/dotnet/positive/lib/Lib.fsproj.fixture",
    )))
    .unwrap();
    assert_eq!(
        lib["targets"],
        json!([
            {"value": "netstandard2.0", "line": 4},
            {"value": "net6.0", "line": 4},
            {"value": "net8.0", "line": 4}
        ])
    );
    let win = serde_json::to_value(parse_msbuild(&read_fixture(
        "tests/fixtures/dotnet/positive/lib/Win.vbproj.fixture",
    )))
    .unwrap();
    assert_eq!(
        win["targets"],
        json!([{"value": "net5.0-windows", "line": 4}])
    );
    let build = serde_json::to_value(parse_msbuild(&read_fixture(
        "tests/fixtures/dotnet/positive/central/Directory.Build.props",
    )))
    .unwrap();
    assert_eq!(build["targets"], json!([{"value": "net6.0", "line": 4}]));
    assert_eq!(build["centralPackageManagement"], true);
    let packages = serde_json::to_value(parse_msbuild(&read_fixture(
        "tests/fixtures/dotnet/positive/central/Directory.Packages.props.fixture",
    )))
    .unwrap();
    assert_eq!(
        packages["packages"],
        json!([
            {"kind": "version", "name": "WindowsAzure.Storage", "version": "9.3.3", "line": 4},
            {"kind": "version", "name": "Serilog", "version": "3.1.1", "line": 5}
        ])
    );
    let dynamic = serde_json::to_value(parse_msbuild(&read_fixture(
        "tests/fixtures/dotnet/negative/Dynamic.csproj.fixture",
    )))
    .unwrap();
    assert_eq!(dynamic["targets"], json!([{"value": "$(Tfm)", "line": 5}]));
    assert_eq!(
        dynamic["packages"],
        json!([
            {"kind": "reference", "name": "WindowsAzure.Storage", "version": "$(StorageVersion)", "line": 11},
            {"kind": "reference", "name": "Microsoft.Extensions.Logging", "version": "5.*", "line": 12},
            {"kind": "reference", "name": "Serilog", "version": "[3.0,4.0)", "line": 13},
            {"kind": "reference", "name": "Unversioned", "line": 15}
        ])
    );
    let conditional = serde_json::to_value(parse_msbuild(
        "<Project>\n<PropertyGroup Condition=\"'$(X)'=='1'\">\n<TargetFramework>net6.0</TargetFramework>\n</PropertyGroup>\n<ItemGroup>\n<PackageReference Include=\"A\" Version=\"1.0.0\" Condition=\"false\" />\n</ItemGroup>\n</Project>",
    ))
    .unwrap();
    assert_eq!(
        conditional,
        json!({"targets": [], "packages": [], "centralPackageManagement": false})
    );
    for name in ["Broken.csproj.fixture", "Directory.Packages.props.fixture"] {
        assert_eq!(
            serde_json::to_value(parse_msbuild(&read_fixture(&format!(
                "tests/fixtures/dotnet/malformed/{name}"
            ))))
            .unwrap(),
            json!({"targets": [], "packages": [], "centralPackageManagement": false})
        );
    }
    assert!(
        serde_json::to_value(parse_msbuild(
            "<Other><TargetFramework>net6.0</TargetFramework></Other>"
        ))
        .unwrap()["targets"]
            .as_array()
            .unwrap()
            .is_empty()
    );
    assert!(serde_json::to_value(parse_msbuild("<Project><PropertyGroup></Project>")).unwrap()["targets"]
        .as_array()
        .unwrap()
        .is_empty());
    assert!(
        serde_json::to_value(parse_msbuild("")).unwrap()["targets"]
            .as_array()
            .unwrap()
            .is_empty()
    );
    let parsed = serde_json::to_value(parse_msbuild(
        "<Project>\n<ItemGroup>\n<PackageReference\n  Include=\"A&amp;B\"\n  Version=\"1.0.0\"\n/>\n</ItemGroup>\n</Project>",
    ))
    .unwrap();
    assert_eq!(
        parsed["packages"],
        json!([{"kind": "reference", "name": "A&B", "version": "1.0.0", "line": 5}])
    );
    assert!(
        serde_json::to_value(parse_msbuild(&format!(
            "<Project>{}</Project>",
            " ".repeat(1024 * 1024 + 1)
        )))
        .unwrap()["targets"]
            .as_array()
            .unwrap()
            .is_empty()
    );
    assert!(
        serde_json::to_value(parse_msbuild(&format!(
            "{}{}",
            "<a>".repeat(200),
            "</a>".repeat(200)
        )))
        .unwrap()["targets"]
            .as_array()
            .unwrap()
            .is_empty()
    );

    assert_eq!(
        parse_packages_lock(&read_fixture(
            "tests/fixtures/dotnet/positive/lock/packages.lock.json.fixture"
        ))
        .unwrap(),
        vec![json!({
            "name": "WindowsAzure.Storage",
            "version": "9.3.3",
            "framework": "net6.0",
            "line": 8
        })]
    );
    assert!(
        parse_packages_lock(&read_fixture(
            "tests/fixtures/dotnet/negative/packages.lock.json.fixture"
        ))
        .unwrap()
        .is_empty()
    );
    assert!(
        parse_packages_lock(&read_fixture(
            "tests/fixtures/dotnet/malformed/packages.lock.json.fixture"
        ))
        .unwrap()
        .is_empty()
    );
    assert!(parse_packages_lock("{ not json").unwrap().is_empty());
}

#[test]
fn java_pom_xml_and_catalog_match_the_baseline() {
    assert_eq!(
        parse_pom(&read_fixture(
            "tests/fixtures/java/positive/maven/pom.xml.fixture"
        ))
        .unwrap(),
        vec![
            json!({"kind": "jdk", "role": "compile-level", "value": "22", "major": 22, "line": 9}),
            json!({"kind": "jdk", "role": "compile-level", "value": "18", "major": 18, "line": 10}),
            json!({"kind": "jdk", "role": "compile-level", "value": "1.8", "major": 8, "line": 11}),
            json!({"kind": "jdk", "role": "compile-level", "value": "1.8", "major": 8, "line": 12}),
            json!({"kind": "dependency", "group": "com.google.collections", "artifact": "google-collections", "version": "1.0", "line": 19}),
            json!({"kind": "jdk", "role": "compile-level", "value": "16", "major": 16, "line": 30}),
            json!({"kind": "jdk", "role": "compile-level", "value": "16", "major": 16, "line": 31}),
        ]
    );
    assert_eq!(
        parse_pom(&read_fixture(
            "tests/fixtures/java/negative/maven/pom.xml.fixture"
        ))
        .unwrap(),
        vec![
            json!({"kind": "dynamic", "role": "compile-level", "value": "${jdk.version}", "line": 12}),
            json!({"kind": "dynamic", "role": "compile-level", "value": "${java.version}", "line": 13}),
            json!({"kind": "jdk", "role": "compile-level", "value": "17", "major": 17, "line": 15}),
        ]
    );
    assert_eq!(
        parse_pom(&read_fixture(
            "tests/fixtures/java/zero/maven/pom.xml.fixture"
        ))
        .unwrap(),
        vec![
            json!({"kind": "jdk", "role": "compile-level", "value": "21", "major": 21, "line": 8})
        ]
    );
    for file in ["pom.xml.fixture", "entity-pom.xml"] {
        assert!(
            parse_pom(&read_fixture(&format!(
                "tests/fixtures/java/malformed/maven/{file}"
            )))
            .unwrap()
            .is_empty()
        );
    }
    for junk in [
        "",
        "\0",
        "<",
        "<project",
        "<project>",
        "<project></other>",
        "<a/><b/>",
        "text",
        "<project>&amp;</project>",
        "<project><![CDATA[x",
    ] {
        assert!(parse_pom(junk).unwrap().is_empty(), "{junk:?}");
    }
    assert!(
        parse_pom("<settings><properties><java.version>22</java.version></properties></settings>")
            .unwrap()
            .is_empty()
    );
    let pom = [
        "<project>",
        "  <build>",
        "    <pluginManagement><plugins><plugin>",
        "      <artifactId>maven-compiler-plugin</artifactId>",
        "      <configuration><release>20</release><compilerArgs><arg>x</arg></compilerArgs></configuration>",
        "    </plugin></plugins></pluginManagement>",
        "    <plugins><plugin>",
        "      <artifactId>maven-surefire-plugin</artifactId>",
        "      <configuration><source>20</source></configuration>",
        "    </plugin></plugins>",
        "  </build>",
        "</project>",
    ]
    .join("\n");
    assert_eq!(
        parse_pom(&pom).unwrap(),
        vec![
            json!({"kind": "jdk", "role": "compile-level", "value": "20", "major": 20, "line": 5})
        ]
    );
    let cdata = "<project xmlns=\"x\">\n  <properties>\n    <java.version>\n      <![CDATA[18]]>\n    </java.version>\n  </properties>\n</project>";
    assert_eq!(
        parse_pom(cdata).unwrap(),
        vec![
            json!({"kind": "jdk", "role": "compile-level", "value": "18", "major": 18, "line": 4})
        ]
    );
    assert_eq!(
        parse_pom("\u{feff}<?xml version=\"1.0\"?>\r\n<project>\r\n<properties>\r\n<java.version>22</java.version>\r\n</properties>\r\n</project>\r\n")
            .unwrap(),
        vec![json!({"kind": "jdk", "role": "compile-level", "value": "22", "major": 22, "line": 4})]
    );
    let dependencies = [
        "<project><dependencies>",
        "<dependency><groupId>a.b</groupId><artifactId>c</artifactId><version>1.0</version></dependency>",
        "<dependency><groupId>a.b</groupId><artifactId>d</artifactId><version>${d.version}</version></dependency>",
        "<dependency><groupId>a.b</groupId><artifactId>e</artifactId></dependency>",
        "<dependency><groupId>a b</groupId><artifactId>f</artifactId><version>1</version></dependency>",
        "</dependencies><dependencyManagement><dependencies>",
        "<dependency><groupId>a.b</groupId><artifactId>g</artifactId><version>1</version></dependency>",
        "</dependencies></dependencyManagement></project>",
    ]
    .join("\n");
    assert_eq!(
        parse_pom(&dependencies).unwrap(),
        vec![
            json!({"kind": "dependency", "group": "a.b", "artifact": "c", "version": "1.0", "line": 2})
        ]
    );
    assert_eq!(
        parse_pom(
            "<project><dependencies><dependency><groupId>g</groupId><artifactId>a</artifactId><version>1\u{0085}0</version></dependency></dependencies></project>",
        )
        .unwrap(),
        vec![
            json!({"kind": "dependency", "group": "g", "artifact": "a", "version": "1\u{0085}0", "line": 1})
        ]
    );
    assert!(parse_pom(&format!(
        "<project><!-- {} --><properties><java.version>22</java.version></properties></project>",
        "x".repeat(POM_MAX_BYTES)
    ))
    .unwrap()
    .is_empty());
    let deep = format!(
        "{}{}",
        "<a>".repeat(MAXIMUM_DEPTH + 2),
        "</a>".repeat(MAXIMUM_DEPTH + 2)
    );
    assert!(parse_xml(&deep).is_none());
    assert!(
        parse_xml(&format!(
            "<project>{}</project>",
            "<e/>".repeat(MAXIMUM_ELEMENTS + 1)
        ))
        .is_none()
    );
    assert!(parse_xml(&format!("<project>{}</project>", "<e/>".repeat(1000))).is_some());

    let source = [
        "<?xml version=\"1.0\"?>",
        "<project a=\">\">",
        "  <!-- <c>ignored</c> -->",
        "  <properties>",
        "    <java.version>",
        "      <![CDATA[ 17 ]]>",
        "    </java.version>",
        "  </properties>",
        "  <empty/>",
        "</project>",
    ]
    .join("\n");
    assert_eq!(
        serde_json::to_value(parse_xml(&source).unwrap()).unwrap(),
        json!({
            "name": "project",
            "text": "",
            "line": 2,
            "children": [
                {
                    "name": "properties",
                    "text": "",
                    "line": 4,
                    "children": [{"name": "java.version", "text": "17", "line": 6, "children": []}]
                },
                {"name": "empty", "text": "", "line": 9, "children": []}
            ]
        })
    );
    assert_eq!(
        serde_json::to_value(parse_xml("<p a=\"1 > 0\">\r\n<![CDATA[x & y]]>\r\n</p>").unwrap())
            .unwrap(),
        json!({"name": "p", "text": "x & y", "line": 2, "children": []})
    );
    for source in [
        "<project>&amp;</project>",
        "<!DOCTYPE project><project/>",
        "<project></other>",
        "<project>",
        "</project>",
        "<a/><b/>",
        "text<a/>",
        "<project><a></project></a>",
        "<project/><!-- unterminated",
        "<project><![CDATA[x",
    ] {
        assert!(parse_xml(source).is_none(), "{source:?}");
    }

    assert_eq!(
        parse_catalog(&read_fixture(
            "tests/fixtures/java/positive/gradle-catalog/gradle/libs.versions.toml"
        ))
        .unwrap(),
        vec![
            json!({"kind": "dependency", "group": "org.springframework.boot", "artifact": "spring-boot", "version": "2.7.18", "line": 5}),
            json!({"kind": "dependency", "group": "org.hibernate", "artifact": "hibernate-entitymanager", "version": "6.0.0.Alpha7", "line": 6}),
        ]
    );
    let ref_source = [
        "[versions]",
        "guava = \"33.0.0-jre\"",
        "",
        "[libraries]",
        "guava-lib = { group = \"com.google.guava\", name = \"guava\", version.ref = \"guava\" }",
    ]
    .join("\n");
    assert_eq!(
        parse_catalog(&ref_source).unwrap(),
        vec![
            json!({"kind": "dependency", "group": "com.google.guava", "artifact": "guava", "version": "33.0.0-jre", "line": 5})
        ]
    );
    let mixed = [
        "[versions]",
        "v = \"1.0\"",
        "",
        "[bundles]",
        "# ignored",
        "",
        "[plugins]",
        "some-plugin = { id = \"com.example\", version.ref = \"v\" }",
        "",
        "[libraries]",
        "# this is a comment",
        "lib = { group = \"g\", name = \"a\", version.ref = \"v\" }",
    ]
    .join("\n");
    assert_eq!(
        parse_catalog(&mixed).unwrap(),
        vec![
            json!({"kind": "catalog-plugin", "alias": "some-plugin", "id": "com.example", "version": "1.0", "line": 8}),
            json!({"kind": "dependency", "group": "g", "artifact": "a", "version": "1.0", "line": 12}),
        ]
    );
    for junk in [
        "",
        "\0",
        "\r\n\r\n",
        "[libraries]",
        "[versions]\n[libraries]\n",
    ] {
        assert!(parse_catalog(junk).unwrap().is_empty(), "{junk:?}");
    }
    assert!(
        parse_catalog(&format!("# {}\n", "x".repeat(CATALOG_MAX_BYTES)))
            .unwrap()
            .is_empty()
    );
    let long_line = format!(
        "{}\n[libraries]\nlib = {{ group = \"g\", name = \"a\", version = \"1.0\" }}\n",
        "x".repeat(CATALOG_MAX_LINE + 1)
    );
    assert_eq!(
        parse_catalog(&long_line).unwrap(),
        vec![
            json!({"kind": "dependency", "group": "g", "artifact": "a", "version": "1.0", "line": 3})
        ]
    );
    let many_lines = format!(
        "[libraries]\n{}",
        (0..CATALOG_MAX_DECLARATIONS + 5)
            .map(|i| format!("lib{i} = {{ group = \"g\", name = \"a{i}\", version = \"1.0\" }}"))
            .collect::<Vec<_>>()
            .join("\n")
    );
    assert_eq!(
        parse_catalog(&many_lines).unwrap().len(),
        CATALOG_MAX_DECLARATIONS
    );
}

#[test]
fn java_gradle_wrapper_and_pins_match_the_baseline() {
    assert_eq!(
        parse_gradle(
            &read_fixture("tests/fixtures/java/positive/gradle-groovy/build.gradle.fixture"),
            None
        ),
        vec![
            json!({"kind": "kotlin-plugin", "value": "1.9.22", "line": 3}),
            json!({"kind": "jdk", "role": "toolchain", "value": "20", "major": 20, "line": 8}),
            json!({"kind": "jdk", "role": "compile-level", "value": "19", "major": 19, "line": 10}),
            json!({"kind": "jdk", "role": "compile-level", "value": "18", "major": 18, "line": 11}),
            json!({"kind": "dependency", "group": "com.google.guava", "artifact": "guava", "version": "33.0.0-jre", "line": 15}),
        ]
    );
    assert_eq!(
        parse_gradle(
            &read_fixture("tests/fixtures/java/positive/gradle-kotlin/build.gradle.kts.fixture"),
            None
        ),
        vec![
            json!({"kind": "kotlin-plugin", "value": "1.9.22", "line": 3}),
            json!({"kind": "jdk", "role": "toolchain", "value": "24", "major": 24, "line": 8}),
            json!({"kind": "jdk", "role": "compile-level", "value": "23", "major": 23, "line": 10}),
            json!({"kind": "dependency", "group": "com.google.guava", "artifact": "guava", "version": "33.0.0-jre", "line": 14}),
        ]
    );
    assert_eq!(
        parse_gradle(
            &read_fixture("tests/fixtures/java/zero/gradle/build.gradle.kts.fixture"),
            None
        ),
        vec![json!({"kind": "jdk", "role": "toolchain", "value": "25", "major": 25, "line": 7})]
    );
    assert_eq!(
        parse_gradle(
            &read_fixture("tests/fixtures/java/negative/gradle/build.gradle.fixture"),
            None
        ),
        vec![
            json!({"kind": "dynamic", "role": "toolchain", "value": "libs.versions.java.get().toInteger()", "line": 7}),
            json!({"kind": "dynamic", "role": "compile-level", "value": "JavaVersion.toVersion(javaVersion)", "line": 9}),
            json!({"kind": "jdk", "role": "compile-level", "value": "17", "major": 17, "line": 10}),
            json!({"kind": "dynamic", "role": "toolchain", "value": "rootProject.ext.jdk", "line": 14}),
        ]
    );
    let source = [
        "sourceCompatibility = 1.8",
        "targetCompatibility JavaVersion.VERSION_1_8",
        "sourceCompatibility = \"11\"",
        "java.sourceCompatibility = JavaVersion.VERSION_17",
        "compile 'a.b:c:1.0:sources@jar'",
        "implementation(\"a.b:d:\\${v}\")",
        "implementation \"a.b:e:$version\"",
        "api('a.b:f:2.0')",
        "kotlin(\"jvm\") version libs.versions.kotlin.get()",
        "id(\"org.jetbrains.kotlin.android\") version \"1.9.0\"",
        "sourceCompatibility = JavaVersion.VERSION_HIGHER",
    ]
    .join("\n");
    assert_eq!(
        parse_gradle(&source, None),
        vec![
            json!({"kind": "jdk", "role": "compile-level", "value": "1.8", "major": 8, "line": 1}),
            json!({"kind": "jdk", "role": "compile-level", "value": "1.8", "major": 8, "line": 2}),
            json!({"kind": "jdk", "role": "compile-level", "value": "11", "major": 11, "line": 3}),
            json!({"kind": "jdk", "role": "compile-level", "value": "17", "major": 17, "line": 4}),
            json!({"kind": "dependency", "group": "a.b", "artifact": "c", "version": "1.0", "line": 5}),
            json!({"kind": "dependency", "group": "a.b", "artifact": "f", "version": "2.0", "line": 8}),
            json!({"kind": "kotlin-plugin", "value": "1.9.0", "line": 10}),
            json!({"kind": "dynamic", "role": "compile-level", "value": "JavaVersion.VERSION_HIGHER", "line": 11}),
        ]
    );
    assert!(
        parse_gradle(
            &read_fixture("tests/fixtures/java/malformed/gradle/build.gradle.fixture"),
            None
        )
        .is_empty()
    );
    for junk in [
        "",
        "\0",
        "/* sourceCompatibility = 17",
        "x = 'abc",
        "x = \"\"\"abc",
        "sourceCompatibility =",
        "{{{{",
        "\r\n\r\n",
    ] {
        assert!(parse_gradle(junk, None).is_empty(), "{junk:?}");
    }
    let scanner = [
        "x = \"not a real declaration: sourceCompatibility = 17\"",
        "// sourceCompatibility = 18",
        "y = \"\"\"",
        "sourceCompatibility = 19",
        "\"\"\"",
        "sourceCompatibility = 20 // trailing comment",
        "z = 'it\\'s'",
    ]
    .join("\n");
    assert_eq!(
        parse_gradle(&scanner, None),
        vec![
            json!({"kind": "jdk", "role": "compile-level", "value": "20", "major": 20, "line": 6})
        ]
    );
    assert!(
        parse_gradle(
            &format!(
                "// {}\nsourceCompatibility = 17\n",
                "x".repeat(GRADLE_MAX_BYTES)
            ),
            None
        )
        .is_empty()
    );
    assert_eq!(
        parse_gradle(
            &format!(
                "{}\nsourceCompatibility = 17\n",
                "x".repeat(GRADLE_MAX_LINE + 1)
            ),
            None
        ),
        vec![
            json!({"kind": "jdk", "role": "compile-level", "value": "17", "major": 17, "line": 2})
        ]
    );
    assert!(
        parse_gradle(
            &format!("sourceCompatibility = {}\n", "1".repeat(GRADLE_MAX_LINE)),
            None
        )
        .is_empty()
    );
    assert_eq!(
        parse_gradle(
            &"sourceCompatibility = 17\n".repeat(GRADLE_MAX_DECLARATIONS + 10),
            None
        )
        .len(),
        GRADLE_MAX_DECLARATIONS
    );
    assert_eq!(
        parse_gradle("\r\nsourceCompatibility = 17\r\n", None),
        vec![
            json!({"kind": "jdk", "role": "compile-level", "value": "17", "major": 17, "line": 2})
        ]
    );
    assert_eq!(
        parse_gradle("éimplementation(\"g:a:1.0\")\n", None),
        vec![
            json!({"kind": "dependency", "group": "g", "artifact": "a", "version": "1.0", "line": 1})
        ]
    );
    assert_eq!(
        parse_gradle(
            &format!("sourceCompatibility = \"17\" // {}\n", "é".repeat(2100)),
            None
        ),
        vec![
            json!({"kind": "jdk", "role": "compile-level", "value": "17", "major": 17, "line": 1})
        ]
    );
    assert_eq!(
        parse_gradle("\u{feff}sourceCompatibility\u{feff}=\u{feff}\"17\"\n", None),
        vec![
            json!({"kind": "jdk", "role": "compile-level", "value": "17", "major": 17, "line": 1})
        ]
    );
    assert_eq!(
        parse_gradle("sourceCompatibility = 1/*é*/7\n", None),
        vec![json!({
            "kind": "dynamic",
            "role": "compile-level",
            "value": "1     7",
            "line": 1
        })]
    );
    assert_eq!(
        parse_gradle("sourceCompatibility = 1/*😀*/7\n", None),
        vec![json!({
            "kind": "dynamic",
            "role": "compile-level",
            "value": "1      7",
            "line": 1
        })]
    );

    assert_eq!(
        parse_wrapper(&read_fixture(
            "tests/fixtures/java/positive/gradle-groovy/gradle/wrapper/gradle-wrapper.properties"
        )),
        vec![json!({
            "kind": "gradle-wrapper",
            "value": "8.5",
            "url": "https://services.gradle.org/distributions/gradle-8.5-bin.zip",
            "line": 3
        })]
    );
    assert_eq!(
        parse_wrapper(&read_fixture(
            "tests/fixtures/java/zero/gradle/gradle/wrapper/gradle-wrapper.properties"
        ))[0]["value"],
        "9.1.0"
    );
    for (source, version) in [
        (
            "distributionUrl: https://services.gradle.org/distributions/gradle-7.6.4-all.zip\n",
            Some("7.6.4"),
        ),
        (
            "distributionUrl https\\://x.test/gradle-8.14-rc-1-bin.zip\n",
            Some("8.14-rc-1"),
        ),
        (
            "distributionUrl=https\\://x.test/gradle-8.5-2023\\\n  0101-bin.zip\n",
            Some("8.5-20230101"),
        ),
        (
            "distributionUrl=https\\://x.test/dist/\\\n  gradle-8.5-bin.zip\n",
            Some("8.5"),
        ),
        (
            "distributionUrl=https\\://x.test/gradle-6.9-bin.zip\ndistributionUrl=https\\://x.test/gradle-8.5-bin.zip\n",
            Some("8.5"),
        ),
        (
            "# distributionUrl=https\\://x.test/gradle-8.5-bin.zip\n! distributionUrl=x\n",
            None,
        ),
        ("distributionUrl=https\\://x.test/custom-bin.zip\n", None),
        (
            "distributionUrl=https\\://x.test/gradle-٨.٥-bin.zip\n",
            None,
        ),
        (
            "\u{feff}distributionUrl=https\\://x.test/gradle-8.5-bin.zip\n",
            Some("8.5"),
        ),
        ("distributionUrl=https\\://x.test/gradle--bin.zip\n", None),
        ("distributionUrl=\n", None),
        ("otherUrl=https\\://x.test/gradle-8.5-bin.zip\n", None),
        (
            "distributionUrl=file\\:///opt/gradle-8.5-bin.zip\r\n",
            Some("8.5"),
        ),
    ] {
        let parsed = parse_wrapper(source);
        let actual = parsed.first().and_then(|entry| entry["value"].as_str());
        assert_eq!(actual, version, "{source}");
    }
    assert!(
        parse_wrapper(&read_fixture(
            "tests/fixtures/java/malformed/gradle/gradle/wrapper/gradle-wrapper.properties"
        ))
        .is_empty()
    );
    for junk in ["", "\0", "=", "distributionUrl", "\\", "distributionUrl=\\"] {
        assert!(parse_wrapper(junk).is_empty(), "{junk:?}");
    }
    assert!(
        parse_wrapper(&format!(
            "# {}\ndistributionUrl=https\\://x.test/gradle-8.5-bin.zip\n",
            "x".repeat(WRAPPER_MAX_BYTES)
        ))
        .is_empty()
    );
    assert!(
        parse_wrapper(&format!(
            "distributionUrl=https\\://x.test/{}/gradle-8.5-bin.zip\n",
            "a".repeat(MAXIMUM_VALUE_LENGTH)
        ))
        .is_empty()
    );

    let pin = |value: &str, major: u64, line: u64| json!({"kind": "jdk", "role": "pin", "value": value, "major": major, "line": line});
    assert_eq!(
        parse_java_version(&read_fixture(
            "tests/fixtures/java/positive/pins/.java-version"
        ))
        .unwrap(),
        vec![pin("16", 16, 1)]
    );
    assert_eq!(
        parse_sdkmanrc(&read_fixture("tests/fixtures/java/positive/pins/.sdkmanrc")).unwrap(),
        vec![pin("18.0.2-tem", 18, 2)]
    );
    assert_eq!(
        parse_java_tool_versions(&read_fixture(
            "tests/fixtures/java/positive/pins/.tool-versions"
        ))
        .unwrap(),
        vec![pin("temurin-22.0.1", 22, 2)]
    );
    assert_eq!(
        parse_java_version(&read_fixture("tests/fixtures/java/zero/pins/.java-version")).unwrap(),
        vec![pin("21", 21, 1)]
    );
    assert_eq!(
        parse_java_version(&read_fixture(
            "tests/fixtures/java/negative/pins/.java-version"
        ))
        .unwrap(),
        vec![pin("17", 17, 1)]
    );
    assert!(
        parse_sdkmanrc(&read_fixture("tests/fixtures/java/negative/pins/.sdkmanrc"))
            .unwrap()
            .is_empty()
    );
    assert!(
        parse_java_tool_versions(&read_fixture(
            "tests/fixtures/java/negative/pins/.tool-versions"
        ))
        .unwrap()
        .is_empty()
    );
    assert_eq!(
        parse_java_version("# comment\n1.8\n17\n").unwrap(),
        vec![pin("1.8", 8, 2)]
    );
    assert_eq!(
        parse_java_version("openjdk64-17.0.1\n").unwrap(),
        vec![pin("openjdk64-17.0.1", 17, 1)]
    );
    assert_eq!(
        parse_sdkmanrc("java = 21.0.1-zulu\r\n").unwrap(),
        vec![pin("21.0.1-zulu", 21, 1)]
    );
    assert_eq!(
        parse_java_tool_versions("java adoptopenjdk-8.0.292+10 temurin-17.0.1 # note\n").unwrap(),
        vec![pin("adoptopenjdk-8.0.292+10", 8, 1)]
    );
    assert_eq!(
        parse_java_tool_versions("\u{feff}nodejs 20\njava 17\n").unwrap(),
        vec![pin("17", 17, 2)]
    );
    assert!(parse_java_version("17\u{0085}\n").unwrap().is_empty());
    assert!(
        parse_java_tool_versions("\u{0085}java 17\n")
            .unwrap()
            .is_empty()
    );
    assert!(
        parse_java_tool_versions("java 17\u{0085}\n")
            .unwrap()
            .is_empty()
    );
    assert!(
        parse_java_tool_versions("java #\u{2028}x\njava 17\n")
            .unwrap()
            .is_empty()
    );
    assert_eq!(
        parse_java_version("latest\n").unwrap(),
        vec![json!({"kind": "dynamic", "role": "pin", "value": "latest", "line": 1})]
    );
    assert_eq!(
        parse_java_tool_versions("java system\n").unwrap(),
        vec![json!({"kind": "dynamic", "role": "pin", "value": "system", "line": 1})]
    );
    assert!(
        parse_java_tool_versions("java path:/usr/lib/jvm/17\n")
            .unwrap()
            .is_empty()
    );
    assert!(
        parse_java_tool_versions("java ref:main\n")
            .unwrap()
            .is_empty()
    );
    assert!(parse_sdkmanrc("java=\n").unwrap().is_empty());
    assert!(parse_sdkmanrc("javax=17\n").unwrap().is_empty());
    for (file, fixture, kind) in [
        (".java-version", "java.javaVersion", 0),
        (".sdkmanrc", "java.sdkmanrc", 0),
        (".tool-versions", "java.toolVersions", 0),
    ] {
        let _ = kind;
        let malformed = read_fixture(&format!("tests/fixtures/java/malformed/pins/{file}"));
        let parsed = match fixture {
            "java.javaVersion" => parse_java_version(&malformed),
            "java.sdkmanrc" => parse_sdkmanrc(&malformed),
            _ => parse_java_tool_versions(&malformed),
        };
        assert!(parsed.unwrap().is_empty(), "{file}");
        for junk in ["", "\0", "\r\n\r\n", "=", "   ", "#"] {
            let parsed = match fixture {
                "java.javaVersion" => parse_java_version(junk),
                "java.sdkmanrc" => parse_sdkmanrc(junk),
                _ => parse_java_tool_versions(junk),
            };
            assert!(parsed.unwrap().is_empty(), "{file} {junk:?}");
        }
    }
    assert!(
        parse_java_version(&format!("# {}\n17\n", "x".repeat(PIN_MAX_BYTES)))
            .unwrap()
            .is_empty()
    );
    assert_eq!(
        parse_java_version(&format!("{}\n17\n", "1".repeat(PIN_MAX_LINE + 1))).unwrap(),
        vec![pin("17", 17, 2)]
    );
}

#[test]
fn ruby_parsers_match_the_baseline() {
    assert_eq!(
        parse_ruby_version(&read_fixture("tests/fixtures/ruby/positive/.ruby-version")),
        vec![json!({"value": "3.2.2", "line": 1})]
    );
    assert_eq!(
        parse_ruby_tool_versions(&read_fixture("tests/fixtures/ruby/positive/.tool-versions"))
            .unwrap(),
        vec![json!({"value": "3.2.2", "line": 2})]
    );
    assert_eq!(
        parse_ruby_version(&read_fixture("tests/fixtures/ruby/zero/.ruby-version")),
        vec![json!({"value": "3.4.0", "line": 1})]
    );
    assert!(
        parse_ruby_version(&read_fixture("tests/fixtures/ruby/negative/.ruby-version")).is_empty()
    );
    assert!(
        parse_ruby_tool_versions(&read_fixture("tests/fixtures/ruby/negative/.tool-versions"))
            .unwrap()
            .is_empty()
    );
    for parser in [0, 1] {
        for junk in [
            "\u{0000}\u{0001}",
            "\u{feff}",
            "}}}",
            "\r\n\r\n",
            &"x".repeat(RUBY_MAX_LINE + 1),
        ] {
            let parsed = if parser == 0 {
                parse_ruby_version(junk)
            } else {
                parse_ruby_tool_versions(junk).unwrap()
            };
            assert!(parsed.is_empty(), "{junk:?}");
        }
    }
    assert_eq!(
        parse_ruby_version(&format!("{}\n3.2.2\n", "x".repeat(RUBY_MAX_LINE + 1))),
        vec![json!({"value": "3.2.2", "line": 2})]
    );
    assert_eq!(
        parse_ruby_tool_versions(&format!("{}\nruby 3.2.2\n", "x".repeat(RUBY_MAX_LINE + 1)))
            .unwrap(),
        vec![json!({"value": "3.2.2", "line": 2})]
    );
    assert!(parse_ruby_version(&"x".repeat(RUBY_MAX_BYTES + 1)).is_empty());
    assert!(
        parse_ruby_tool_versions(&"x".repeat(RUBY_MAX_BYTES + 1))
            .unwrap()
            .is_empty()
    );
    assert_eq!(
        parse_ruby_version("3.2.2\r\n"),
        vec![json!({"value": "3.2.2", "line": 1})]
    );
    assert_eq!(
        parse_ruby_version("\n# pinned\n  3.2.2  \n"),
        vec![json!({"value": "3.2.2", "line": 3})]
    );
    assert_eq!(
        parse_ruby_tool_versions("nodejs 20.11.0\r\nruby 3.2.2\r\n").unwrap(),
        vec![json!({"value": "3.2.2", "line": 2})]
    );
    assert_eq!(
        parse_ruby_tool_versions("# ruby 3.2.2\n  ruby\t3.2.2 # pinned\n").unwrap(),
        vec![json!({"value": "3.2.2", "line": 2})]
    );
    assert!(parse_ruby_version("3.2.2\n3.4.0\n").is_empty());
    assert!(parse_ruby_version("3.2.2\nsystem\n").is_empty());
    assert_eq!(
        parse_ruby_tool_versions("ruby 3.2.2 3.1.4\n").unwrap(),
        vec![
            json!({"value": "3.2.2", "line": 1}),
            json!({"value": "3.1.4", "line": 1})
        ]
    );
    assert!(
        parse_ruby_tool_versions("ruby 3.2.2 ${RUBY_VERSION}\n")
            .unwrap()
            .is_empty()
    );
    assert!(parse_ruby_tool_versions("ruby\n").unwrap().is_empty());
    assert!(
        parse_ruby_tool_versions("ruby latest\n")
            .unwrap()
            .is_empty()
    );
    assert!(
        parse_ruby_tool_versions("ruby system\n")
            .unwrap()
            .is_empty()
    );
    assert_eq!(
        parse_ruby_version("3.2\n"),
        vec![json!({"value": "3.2", "line": 1})]
    );
    assert_eq!(
        parse_ruby_version("ruby-3.2.2\n"),
        vec![json!({"value": "ruby-3.2.2", "line": 1})]
    );
    assert_eq!(
        parse_ruby_version("3.2.2p53\n"),
        vec![json!({"value": "3.2.2p53", "line": 1})]
    );
    assert_eq!(
        parse_ruby_tool_versions("ruby 3.2\n").unwrap(),
        vec![json!({"value": "3.2", "line": 1})]
    );
    assert_eq!(
        parse_ruby_tool_versions("ruby ruby-3.2.2\n").unwrap(),
        vec![json!({"value": "ruby-3.2.2", "line": 1})]
    );
    assert!(parse_ruby_version("jruby-9.4.5.0\n").is_empty());
    assert_eq!(
        parse_ruby_tool_versions("jruby 9.4.5.0\nruby 3.2.2\n").unwrap(),
        vec![json!({"value": "3.2.2", "line": 2})]
    );
    assert!(
        parse_ruby_tool_versions("\u{0085}ruby 3.2.2\n")
            .unwrap()
            .is_empty()
    );
    assert!(
        parse_ruby_tool_versions("ruby 3.2.2\u{0085}\n")
            .unwrap()
            .is_empty()
    );
    assert_eq!(
        parse_ruby_tool_versions("ruby 3.2.2 #\u{2028}x\nruby 3.3.0\n").unwrap(),
        vec![json!({"value": "3.3.0", "line": 2})]
    );
    assert_eq!(
        parse_ruby_tool_versions("ruby 3.2.2 #\rx\nruby 3.3.0\n").unwrap(),
        vec![json!({"value": "3.3.0", "line": 2})]
    );

    assert_eq!(
        parse_gemfile(&read_fixture(
            "tests/fixtures/ruby/positive/Gemfile.fixture"
        )),
        vec![
            json!({"kind": "ruby", "value": "3.2.2", "line": 3}),
            json!({"kind": "gem", "name": "rack", "value": "2.2.8", "line": 5}),
            json!({"kind": "gem", "name": "rake", "value": "13.0.6", "line": 8}),
        ]
    );
    assert_eq!(
        parse_gemfile(&read_fixture("tests/fixtures/ruby/zero/Gemfile.fixture")),
        vec![
            json!({"kind": "ruby", "value": "3.4.0", "line": 3}),
            json!({"kind": "gem", "name": "rake", "value": "13.2.1", "line": 5}),
        ]
    );
    assert!(
        parse_gemfile(&read_fixture(
            "tests/fixtures/ruby/negative/Gemfile.fixture"
        ))
        .is_empty()
    );
    assert!(
        parse_gemfile(&read_fixture(
            "tests/fixtures/ruby/malformed/Gemfile.fixture"
        ))
        .is_empty()
    );
    for junk in [
        "gem \"rack\", \"1.0\n",
        "gem \"rack\", ENV.fetch(\n",
        "\u{0000}\u{0001}",
        "\u{feff}",
        "}}}",
        "\r\n\r\n",
    ] {
        assert!(parse_gemfile(junk).is_empty(), "{junk:?}");
    }
    assert_eq!(
        parse_gemfile("ruby '3.2.2'\r\ngem 'rack', '~> 2.2' # pinned\r\n"),
        vec![
            json!({"kind": "ruby", "value": "3.2.2", "line": 1}),
            json!({"kind": "gem", "name": "rack", "value": "~> 2.2", "line": 2}),
        ]
    );
    assert_eq!(
        parse_gemfile("group :test do\n  gem \"rspec\", \"3.12.0\"\nend\n"),
        vec![json!({"kind": "gem", "name": "rspec", "value": "3.12.0", "line": 2})]
    );
    assert!(parse_gemfile(&"x".repeat(RUBY_MAX_BYTES + 1)).is_empty());
    assert_eq!(
        parse_gemfile(&format!(
            "{}\ngem \"rack\", \"2.2.8\"\n",
            "x".repeat(RUBY_MAX_LINE + 1)
        )),
        vec![json!({"kind": "gem", "name": "rack", "value": "2.2.8", "line": 2})]
    );
    for source in [
        "ruby ENV[\"RUBY_VERSION\"]\n",
        "ruby file: \".ruby-version\"\n",
        "ruby \"3.2.2\", engine: \"ruby\"\n",
        "ruby \"latest\"\n",
        "gem \"dynamic\", ENV.fetch(\"GEM_VERSION\")\n",
        "gem \"interpolated\", \"#{GEM_VERSION}\"\n",
        "gem \"template\", \"${GEM_VERSION}\"\n",
        "gem \"floating\"\n",
        "gem \"from-git\", git: \"https://example.com/x.git\"\n",
        "gem \"from-path\", path: \"../x\"\n",
        "gem \"from-git\", \"1.2.3\", git: \"https://example.com/x.git\"\n",
        "gem \"from-path\", \"1.2.3\", path: \"../x\"\n",
        "gem \"rack\", \"\"\n",
    ] {
        assert!(parse_gemfile(source).is_empty(), "{source:?}");
    }
    assert_eq!(
        parse_gemfile("gem \"rack\", \"2.2.8\", require: false\n"),
        vec![json!({"kind": "gem", "name": "rack", "value": "2.2.8", "line": 1})]
    );

    assert_eq!(
        parse_gemfile_lock(&read_fixture(
            "tests/fixtures/ruby/positive/Gemfile.lock.fixture"
        )),
        vec![
            json!({"kind": "gem", "name": "rack", "value": "2.2.8", "line": 4}),
            json!({"kind": "gem", "name": "rake", "value": "13.0.6", "line": 5}),
            json!({"kind": "ruby", "value": "3.2.2p53", "line": 15}),
        ]
    );
    assert_eq!(
        parse_gemfile_lock(&read_fixture(
            "tests/fixtures/ruby/zero/Gemfile.lock.fixture"
        )),
        vec![
            json!({"kind": "gem", "name": "rake", "value": "13.2.1", "line": 4}),
            json!({"kind": "ruby", "value": "3.4.0p0", "line": 13}),
        ]
    );
    assert!(
        parse_gemfile_lock(&read_fixture(
            "tests/fixtures/ruby/negative/Gemfile.lock.fixture"
        ))
        .is_empty()
    );
    assert!(
        parse_gemfile_lock(&read_fixture(
            "tests/fixtures/ruby/malformed/Gemfile.lock.fixture"
        ))
        .is_empty()
    );
    for junk in [
        "GEM\n  specs:\n    rack (2.2.8\n",
        "GEM\n  specs:\n    rack (2.2.8)\n    broken (\n",
        "GEM\n  specs:\n    rack ()\n",
        "\u{0000}\u{0001}",
        "\u{feff}",
        "}}}",
        "\r\n\r\n",
    ] {
        assert!(parse_gemfile_lock(junk).is_empty(), "{junk:?}");
    }
    let contents = [
        "GEM",
        "  remote: https://rubygems.org/",
        "  specs:",
        "    rails (7.1.3)",
        "      actionpack (= 7.1.3)",
        "    rake (13.0.6)",
        "",
        "GIT",
        "  remote: https://example.com/local.git",
        "  specs:",
        "    local-gem (0.1.0)",
        "",
        "PATH",
        "  remote: .",
        "  specs:",
        "    local (0.0.1)",
        "",
        "PLATFORMS",
        "  ruby",
        "",
        "DEPENDENCIES",
        "  rails (~> 7.1.3)",
        "  rake (= 13.0.6)",
        "",
        "BUNDLED WITH",
        "   2.4.10",
    ]
    .join("\n");
    assert_eq!(
        parse_gemfile_lock(&contents),
        vec![
            json!({"kind": "gem", "name": "rails", "value": "7.1.3", "line": 4}),
            json!({"kind": "gem", "name": "rake", "value": "13.0.6", "line": 6}),
        ]
    );
    assert_eq!(
        parse_gemfile_lock(
            "GEM\r\n  specs:\r\n    rack (2.2.8)\r\n\r\nRUBY VERSION\r\n   ruby 3.2.2p53\r\n"
        ),
        vec![
            json!({"kind": "gem", "name": "rack", "value": "2.2.8", "line": 3}),
            json!({"kind": "ruby", "value": "3.2.2p53", "line": 6}),
        ]
    );
    assert!(parse_gemfile_lock("CHECKSUMS\n  rake (13.0.6) sha256=abc\n").is_empty());
    assert!(parse_gemfile_lock(&"x".repeat(RUBY_MAX_BYTES + 1)).is_empty());
    assert_eq!(
        parse_gemfile_lock(&format!(
            "{}\nGEM\n  specs:\n    rack (2.2.8)\n",
            "x".repeat(RUBY_MAX_LINE + 1)
        )),
        vec![json!({"kind": "gem", "name": "rack", "value": "2.2.8", "line": 4})]
    );
    assert_eq!(
        parse_gemfile_lock("GEM\n  specs:\n    nokogiri (1.16.2-x86_64-linux)\n"),
        vec![json!({"kind": "gem", "name": "nokogiri", "value": "1.16.2-x86_64-linux", "line": 3})]
    );

    let req = |items: &[&str]| {
        allowed_ruby_lines(&items.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>())
    };
    assert_eq!(
        req(&[">= 2.5.0", "< 2.7.0"]),
        Some(vec!["2.5".into(), "2.6".into()])
    );
    assert_eq!(
        req(&[">= 2.5.0", "< 3.2.0"]),
        Some(vec![
            "2.5".into(),
            "2.6".into(),
            "2.7".into(),
            "3.0".into(),
            "3.1".into()
        ])
    );
    assert_eq!(
        req(&["~> 2.5"]),
        Some(vec!["2.5".into(), "2.6".into(), "2.7".into()])
    );
    assert_eq!(req(&["~> 2.5.1"]), Some(vec!["2.5".into()]));
    assert_eq!(req(&["2.6.3"]), Some(vec!["2.6".into()]));
    assert_eq!(
        req(&["<= 2.6"]),
        Some(vec![
            "2.0".into(),
            "2.1".into(),
            "2.2".into(),
            "2.3".into(),
            "2.4".into(),
            "2.5".into(),
            "2.6".into()
        ])
    );
    for items in [
        vec![">= 2.5.0"],
        vec!["!= 2.5.0"],
        vec!["> 3"],
        vec!["latest"],
        vec!["~> x"],
        vec!["<= 3.٢"],
        vec![],
    ] {
        assert_eq!(req(&items), None, "{items:?}");
    }
    assert_eq!(
        parse_gemfile("source 'x'\nruby '>= 2.5.0', '< 2.7.0'\n"),
        vec![json!({"kind": "ruby", "value": ">= 2.5.0, < 2.7.0", "line": 2})]
    );
    assert_eq!(
        parse_gemfile("ruby '3.1.4'\n"),
        vec![json!({"kind": "ruby", "value": "3.1.4", "line": 1})]
    );
    assert!(
        parse_gemfile("ruby '3.1.4', engine: 'jruby'\nruby File.read('.ruby-version')\n")
            .is_empty()
    );
}

#[test]
fn scala_parsers_match_the_baseline() {
    assert!(parse_scala_version("").is_empty());
    assert!(parse_build_sbt("").is_empty());
    assert!(parse_build_properties("").is_empty());
    assert!(parse_scala_version(&"x".repeat(1024 * 1024 + 1)).is_empty());
    assert!(parse_build_sbt(&"x".repeat(1024 * 1024 + 1)).is_empty());
    assert!(parse_build_properties(&"x".repeat(1024 * 1024 + 1)).is_empty());
    assert!(parse_scala_version(&format!("{}\n", "x".repeat(4097))).is_empty());
    assert!(parse_build_sbt(&format!("{}\n", "x".repeat(4097))).is_empty());
    assert!(parse_build_properties(&format!("{}\n", "x".repeat(4097))).is_empty());
    for junk in ["\u{0000}\u{0001}\u{0002}", "\u{feff}", "}}}{{{", "\r\n\r\n"] {
        let _ = parse_scala_version(junk);
        let _ = parse_build_sbt(junk);
        let _ = parse_build_properties(junk);
    }
    assert_eq!(
        parse_scala_version(&read_fixture(
            "tests/fixtures/scala/positive/.scala-version"
        )),
        vec![json!({"value": "2.11.12", "line": 1})]
    );
    assert_eq!(
        parse_scala_version(&read_fixture("tests/fixtures/scala/zero/.scala-version")),
        vec![json!({"value": "2.13.16", "line": 1})]
    );
    assert!(
        parse_scala_version(&read_fixture(
            "tests/fixtures/scala/malformed/.scala-version"
        ))
        .is_empty()
    );
    assert!(parse_scala_version("2.11.12\n2.13.14\n").is_empty());
    assert!(parse_scala_version("system\n").is_empty());
    assert!(parse_scala_version("# comment only\n").is_empty());
    assert_eq!(
        parse_scala_version("\u{feff}2.11.12\n"),
        vec![json!({"value": "2.11.12", "line": 1})]
    );
    assert!(parse_scala_version("\u{0085}2.13.14\n").is_empty());
    assert!(parse_scala_version("2.11.12 #\u{2028}x\n").is_empty());
    assert!(parse_scala_version("2.11.12 #\rx\n").is_empty());
    assert_eq!(
        parse_build_sbt(&read_fixture(
            "tests/fixtures/scala/positive/build.sbt.fixture"
        )),
        vec![json!({"kind": "scala", "value": "2.11.12", "line": 7})]
    );
    assert_eq!(
        parse_build_sbt(&read_fixture(
            "tests/fixtures/scala/negative/build.sbt.fixture"
        )),
        vec![json!({"kind": "scala", "value": "2.13.14", "line": 7})]
    );
    assert!(
        parse_build_sbt(&read_fixture(
            "tests/fixtures/scala/malformed/build.sbt.fixture"
        ))
        .is_empty()
    );
    assert_eq!(
        parse_build_sbt("ThisBuild / scalaVersion := \"2.11.12\"\n"),
        vec![json!({"kind": "scala", "value": "2.11.12", "line": 1})]
    );
    assert_eq!(
        parse_build_sbt("scalaVersion in ThisBuild := \"2.11.12\"\n"),
        vec![json!({"kind": "scala", "value": "2.11.12", "line": 1})]
    );
    assert_eq!(
        parse_build_sbt("scalaVersion := \"2.11.12\",\n"),
        vec![json!({"kind": "scala", "value": "2.11.12", "line": 1})]
    );
    assert_eq!(
        parse_build_sbt("\u{feff}scalaVersion := \"2.11.12\"\n"),
        vec![json!({"kind": "scala", "value": "2.11.12", "line": 1})]
    );
    assert_eq!(
        parse_build_sbt("scalaVersion\u{feff}:=\u{feff}\"2.11.12\"\n"),
        vec![json!({"kind": "scala", "value": "2.11.12", "line": 1})]
    );
    assert!(parse_build_sbt("scalaVersion := s\"2.11.12\"\n").is_empty());
    assert_eq!(
        parse_build_properties(&read_fixture(
            "tests/fixtures/scala/positive/project/build.properties"
        )),
        vec![json!({"kind": "sbt", "value": "0.13.18", "line": 1})]
    );
    assert_eq!(
        parse_build_properties(&read_fixture(
            "tests/fixtures/scala/zero/project/build.properties"
        )),
        vec![json!({"kind": "sbt", "value": "1.10.2", "line": 1})]
    );
    assert_eq!(
        parse_build_properties("\u{feff}sbt.version=1.9.9\n"),
        vec![json!({"kind": "sbt", "value": "1.9.9", "line": 1})]
    );
    assert!(parse_build_properties("sbt.version\u{0085}=\u{0085}1.9.9\n").is_empty());
    assert!(parse_build_properties("sbt.version=1.9.9 #\u{2028}x\n").is_empty());
    assert!(
        parse_build_properties(&read_fixture(
            "tests/fixtures/scala/malformed/project/build.properties"
        ))
        .is_empty()
    );
}
