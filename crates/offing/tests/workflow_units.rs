use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use flate2::Compression;
use flate2::write::GzEncoder;
use offing::port::action_tree::{
    ActionTreeApi, ActionTreeSource, action_tree_detector_analyze, action_tree_detector_scan,
};
use offing::port::detectors::container::image_lifecycle::image_lifecycle;
use offing::port::detectors::container::os_packages::{
    judge_installed_packages, load_distribution_data,
};
use offing::port::detectors::container::package_database::{
    PACKAGE_DATABASES, PackageSource, read_package_database,
};
use offing::port::detectors::container::parse_compose::parse_compose;
use offing::port::detectors::container::parse_devcontainer::parse_devcontainer;
use offing::port::detectors::container::parse_dockerfile::{MAXIMUM_INPUT_BYTES, parse_dockerfile};
use offing::port::detectors::container::rootfs::{
    find_rootfs_snapshots, parse_java_release, parse_node_version_header, parse_os_release,
    read_rootfs,
};
use offing::port::detectors::container::rpmdb::parse_rpm_database;
use offing::port::detectors::database::parse_compose::parse_database_compose;
use offing::port::detectors::github_actions::GitHubActionsDetector;
use offing::port::job_deadlines::with_job_deadlines;
use offing::port::lineage::index::{ImageChain, LineageLink, repository_lineage};
use offing::port::lineage::render::{chain_evidence, render_lineage_mermaid, render_lineage_text};
use offing::port::required::{CoreResult, JsError};
use offing::types::DetectorContext;
use std::io::Write;

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn fixture(relative: &str) -> String {
    std::fs::read_to_string(repo_root().join("tests/fixtures").join(relative)).unwrap()
}

fn temp_dir(label: &str) -> PathBuf {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let id = NEXT.fetch_add(1, Ordering::Relaxed);
    let path = std::env::temp_dir().join(format!(
        "offing-workflow-unit-{label}-{}-{id}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&path);
    std::fs::create_dir_all(&path).unwrap();
    path
}

struct PayRoot(PathBuf);

impl PayRoot {
    fn new(label: &str, files: &[(&str, &str)]) -> Self {
        let path = temp_dir(label);
        for (name, contents) in files {
            let full = path.join(name);
            if let Some(parent) = full.parent() {
                std::fs::create_dir_all(parent).unwrap();
            }
            std::fs::write(full, contents).unwrap();
        }
        Self(path)
    }
    fn path(&self) -> &str {
        self.0.to_str().unwrap()
    }
}

impl Drop for PayRoot {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[test]
fn container_fixture_expectations_hold_on_repository_bytes() {
    let dockerfile = parse_dockerfile(&fixture("container/positive/image.fixture"));
    assert_eq!(
        dockerfile
            .iter()
            .map(|declaration| serde_json::to_value(declaration).unwrap())
            .collect::<Vec<_>>(),
        vec![
            serde_json::json!({"kind": "image", "value": "node:16", "line": 2}),
            serde_json::json!({"kind": "image", "value": "node:16-alpine", "line": 5}),
            serde_json::json!({"kind": "image", "value": "docker.io/library/python:3.8-slim", "line": 8}),
        ]
    );
    assert_eq!(
        parse_dockerfile(&fixture("container/positive/api.image.fixture"))[0],
        offing::port::detectors::container::parse_dockerfile::DockerfileDeclaration::Image {
            value: "postgres:11.5-bullseye".into(),
            line: 1,
        }
    );
    assert!(parse_dockerfile(&fixture("container/malformed/image.fixture")).is_empty());
    assert!(parse_dockerfile(&"x".repeat(MAXIMUM_INPUT_BYTES + 1)).is_empty());

    let compose = parse_compose(&fixture("container/positive/compose.yaml")).unwrap();
    assert_eq!(
        compose
            .iter()
            .map(|item| (item.kind.as_str(), item.value.as_str(), item.line))
            .collect::<Vec<_>>(),
        vec![("image", "postgres:11", 3), ("image", "redis:5-alpine", 5)]
    );
    assert_eq!(
        parse_compose(&fixture("container/negative/compose.yaml"))
            .unwrap()
            .iter()
            .map(|item| (item.kind.as_str(), item.value.as_str(), item.line))
            .collect::<Vec<_>>(),
        vec![
            ("dynamic", "${APP_IMAGE}", 3),
            ("image", "node:latest", 8),
            ("image", "node:24", 10)
        ]
    );
    assert!(
        parse_compose(&fixture("container/malformed/compose.yaml"))
            .unwrap()
            .is_empty()
    );
    assert!(
        parse_compose("services:\n  a:\n    image: &i node:16\n  b:\n    image: *i\n")
            .unwrap()
            .is_empty()
    );
    assert!(
        parse_compose(&format!(
            "services:\n  a:\n    image: node:16\n#{}",
            "x".repeat(1024 * 1024)
        ))
        .unwrap()
        .is_empty()
    );

    let devcontainer =
        parse_devcontainer("{\n  // c\n  /* block */\n  \"image\": \"node:16\", // tail\n}")
            .unwrap();
    assert_eq!(
        (devcontainer[0].value.as_str(), devcontainer[0].line),
        ("node:16", 4)
    );

    let database = parse_database_compose(&fixture("database/positive/compose.yaml")).unwrap();
    assert_eq!(
        database
            .iter()
            .map(|item| (item.product.as_str(), item.value.as_str(), item.line))
            .collect::<Vec<_>>(),
        vec![
            ("postgres", "12", 3),
            ("mysql", "5.7", 7),
            ("redis", "7.0", 11)
        ]
    );
    assert!(
        parse_database_compose(&fixture("database/negative/compose.yaml"))
            .unwrap()
            .is_empty()
    );
}

#[test]
fn package_databases_and_claims_match_fixture_samples() {
    let data = load_distribution_data().unwrap();
    let debian = read_rootfs(
        repo_root()
            .join("tests/fixtures/os-packages/debian")
            .to_str()
            .unwrap(),
    )
    .unwrap();
    let results = judge_installed_packages(
        debian.packages.as_ref().unwrap(),
        debian.os_release.as_ref(),
        &data,
    )
    .unwrap();
    let apt = results
        .findings
        .iter()
        .find(|finding| finding.rule_id == "distro.debian.apt.eol-2028-06-30")
        .unwrap();
    assert_eq!(
        (apt.location.path.as_str(), apt.location.line),
        ("var/lib/dpkg/status", Some(48.0))
    );
    assert_eq!(results.unclassified.len(), 1);
    assert_eq!(
        results.unclassified[0].reference,
        "80 of 88 installed packages"
    );

    let ubi_raw = {
        let encoded = fixture("os-packages/ubi/rpmdb.sqlite.gz.base64");
        let compressed = decode_base64(trim(&encoded));
        gunzip(&compressed)
    };
    let packages = parse_rpm_database(&ubi_raw);
    assert!(packages.iter().any(|package| package.name == "openssl"));
    assert!(PACKAGE_DATABASES.is_match("var/lib/dpkg/status"));
}

fn trim(text: &str) -> &str {
    text.trim()
}

fn decode_base64(text: &str) -> Vec<u8> {
    let mut values = Vec::new();
    for byte in text.bytes() {
        let value = match byte {
            b'A'..=b'Z' => Some(byte - b'A'),
            b'a'..=b'z' => Some(byte - b'a' + 26),
            b'0'..=b'9' => Some(byte - b'0' + 52),
            b'+' => Some(62),
            b'/' => Some(63),
            _ => None,
        };
        if let Some(value) = value {
            values.push(value);
        }
    }
    let mut output = Vec::new();
    let mut index = 0;
    while index + 4 <= values.len() {
        let (a, b, c, d) = (
            values[index],
            values[index + 1],
            values[index + 2],
            values[index + 3],
        );
        output.push((a << 2) | (b >> 4));
        output.push((b << 4) | (c >> 2));
        output.push((c << 6) | d);
        index += 4;
    }
    if values.len() - index >= 2 {
        let (a, b) = (values[index], values[index + 1]);
        output.push((a << 2) | (b >> 4));
        if values.len() - index == 3 {
            output.push((b << 4) | (values[index + 2] >> 2));
        }
    }
    output
}

fn gunzip(data: &[u8]) -> Vec<u8> {
    use std::io::Read;
    let mut decoder = flate2::read::GzDecoder::new(data);
    let mut out = Vec::new();
    decoder.read_to_end(&mut out).unwrap();
    out
}

fn fixture_files(dir: &Path) -> Vec<(String, Vec<u8>)> {
    let mut files = Vec::new();
    fn walk(current: &Path, prefix: &str, files: &mut Vec<(String, Vec<u8>)>) {
        let mut entries: Vec<_> = std::fs::read_dir(current)
            .unwrap()
            .filter_map(Result::ok)
            .collect();
        entries.sort_by_key(|entry| entry.file_name());
        for entry in entries {
            let name = entry.file_name().to_string_lossy().into_owned();
            if name == "README.md" {
                continue;
            }
            let path = format!("{prefix}{name}");
            if entry.file_type().unwrap().is_dir() {
                walk(&entry.path(), &format!("{path}/"), files);
            } else {
                files.push((path, std::fs::read(entry.path()).unwrap()));
            }
        }
    }
    walk(dir, "", &mut files);
    files
}

fn tar_header(path: &str, size: usize, type_flag: &str) -> Vec<u8> {
    let mut header = vec![0u8; 512];
    header[..path.len()].copy_from_slice(path.as_bytes());
    let size_text = format!("{size:011o}");
    header[124..124 + size_text.len()].copy_from_slice(size_text.as_bytes());
    header[156] = type_flag.as_bytes()[0];
    header[257..262].copy_from_slice(b"ustar");
    header[263..265].copy_from_slice(b"00");
    header
}

fn tar(files: &[(String, Vec<u8>)], prefix: &str) -> Vec<u8> {
    let mut output = Vec::new();
    for (path, contents) in files {
        output.extend_from_slice(&tar_header(&format!("{prefix}{path}"), contents.len(), "0"));
        output.extend_from_slice(contents);
        let padding = (512 - contents.len() % 512) % 512;
        output.extend(std::iter::repeat_n(0u8, padding));
    }
    output.extend(std::iter::repeat_n(0u8, 1024));
    output
}

#[test]
fn rootfs_reads_fixture_tar_gzip_and_rejects_escapes() {
    let fixture_root = repo_root().join("tests/fixtures/container-rootfs");
    let snapshot = read_rootfs(fixture_root.to_str().unwrap()).unwrap();
    assert_eq!(snapshot.os_release.as_ref().unwrap().id, "debian");
    assert_eq!(
        snapshot.os_release.as_ref().unwrap().version_id.as_deref(),
        Some("11")
    );
    assert_eq!(snapshot.os_release.as_ref().unwrap().line, 3);
    assert_eq!(
        snapshot
            .runtimes
            .iter()
            .map(|runtime| (
                runtime.runtime.as_str(),
                runtime.version.as_str(),
                runtime.path.as_str(),
                runtime.line
            ))
            .collect::<Vec<_>>(),
        vec![
            (
                "dotnet",
                "6.0.21",
                "usr/share/dotnet/shared/Microsoft.NETCore.App/6.0.21",
                1
            ),
            ("golang", "1.20.14", "usr/local/go/VERSION", 1),
            (
                "java",
                "13.0.14",
                "usr/lib/jvm/java-13-openjdk-amd64/release",
                2
            ),
            (
                "nodejs",
                "16.20.2",
                "usr/local/include/node/node_version.h",
                1
            ),
            ("php", "8.1", "usr/bin/php8.1", 1),
            ("python", "3.12", "usr/local/lib/python3.12", 1),
            ("python", "3.9", "usr/local/lib/python3.9", 1),
            ("ruby", "3.1.0", "usr/local/lib/ruby/3.1.0", 1),
        ]
    );

    let files = fixture_files(&fixture_root);
    let root = temp_dir("rootfs-archives");
    std::fs::write(root.join("image.tar"), tar(&files, "")).unwrap();
    let mut encoder = GzEncoder::new(Vec::new(), Compression::default());
    encoder.write_all(&tar(&files, "rootfs/")).unwrap();
    std::fs::write(root.join("image.tgz"), encoder.finish().unwrap()).unwrap();
    let snapshots = find_rootfs_snapshots(root.to_str().unwrap());
    assert_eq!(snapshots.len(), 2);
    assert_eq!(
        snapshots[0].os_release.as_ref().unwrap().path,
        "image.tar!etc/os-release"
    );
    assert_eq!(
        snapshots[1].os_release.as_ref().unwrap().path,
        "image.tgz!etc/os-release"
    );

    let dotted = temp_dir("rootfs-dot");
    std::fs::write(dotted.join("image.tar"), tar(&files, "./")).unwrap();
    assert_eq!(
        read_rootfs(dotted.join("image.tar").to_str().unwrap())
            .unwrap()
            .os_release
            .unwrap()
            .path,
        "image.tar!etc/os-release"
    );
    let malformed = temp_dir("rootfs-bad");
    std::fs::write(
        malformed.join("source.tar"),
        tar(&[("README.md".into(), b"hello\n".to_vec())], ""),
    )
    .unwrap();
    assert!(read_rootfs(malformed.join("source.tar").to_str().unwrap()).is_none());
    assert!(read_rootfs(malformed.join("missing").to_str().unwrap()).is_none());
    std::fs::write(malformed.join("image.tar.gz"), b"not a gzip stream").unwrap();
    assert!(find_rootfs_snapshots(malformed.to_str().unwrap()).is_empty());
    let _ = std::fs::remove_dir_all(root);
    let _ = std::fs::remove_dir_all(dotted);
    let _ = std::fs::remove_dir_all(malformed);

    assert_eq!(parse_os_release("export ID=debian\n").unwrap().id, "debian");
    assert_eq!(
        parse_node_version_header("#define NODE_MAJOR_VERSION 18\n")
            .unwrap()
            .version,
        "18.0.0"
    );
    assert_eq!(
        parse_java_release("JAVA_VERSION=\"17.0.9\"\n")
            .unwrap()
            .version,
        "17.0.9"
    );

    #[cfg(unix)]
    {
        use std::os::unix::fs::symlink;
        let outside = temp_dir("rootfs-outside");
        let host_file = outside.join("os-release");
        std::fs::write(&host_file, "ID=debian\nVERSION_ID=\"11\"\n").unwrap();
        let root = temp_dir("rootfs-link");
        std::fs::create_dir_all(root.join("etc")).unwrap();
        symlink(&host_file, root.join("etc/os-release")).unwrap();
        assert!(read_rootfs(root.to_str().unwrap()).is_none());
        let inside = temp_dir("rootfs-relative");
        std::fs::create_dir_all(inside.join("usr/lib")).unwrap();
        std::fs::create_dir_all(inside.join("etc")).unwrap();
        std::fs::write(
            inside.join("usr/lib/os-release"),
            "ID=debian\nVERSION_ID=\"11\"\n",
        )
        .unwrap();
        symlink("../usr/lib/os-release", inside.join("etc/os-release")).unwrap();
        assert_eq!(
            read_rootfs(inside.to_str().unwrap())
                .unwrap()
                .os_release
                .unwrap()
                .path,
            "etc/os-release"
        );
        let _ = std::fs::remove_dir_all(outside);
        let _ = std::fs::remove_dir_all(root);
        let _ = std::fs::remove_dir_all(inside);
    }
}

fn write_lineage_fixture() -> PathBuf {
    let root = temp_dir("lineage");
    let source = repo_root().join("tests/fixtures/lineage");
    let mapping = [
        (
            ".devcontainer/devcontainer.json",
            ".devcontainer/devcontainer.json",
        ),
        (".github/workflows/base.yml", ".github/workflows/base.yml"),
        ("app.image.fixture", "app.Dockerfile"),
        ("compose.yaml", "compose.yaml"),
        ("image.fixture", "Dockerfile"),
        ("images/base.image.fixture", "images/base.Dockerfile"),
    ];
    for (from, to) in mapping {
        let target = root.join(to);
        std::fs::create_dir_all(target.parent().unwrap()).unwrap();
        std::fs::copy(source.join(from), target).unwrap();
    }
    root
}

#[test]
fn lineage_fixture_keeps_stage_chains_and_rendering() {
    let root = write_lineage_fixture();
    let result = repository_lineage(root.to_str().unwrap()).unwrap();
    let chain = result
        .chains
        .iter()
        .find(|chain| chain.path == "Dockerfile")
        .unwrap();
    assert_eq!(chain.stage.as_deref(), Some("final"));
    assert_eq!(
        chain
            .links
            .iter()
            .map(|link| (link.reference.as_str(), link.line, link.parents.clone()))
            .collect::<Vec<_>>(),
        vec![
            ("empty", 6, vec![]),
            ("scratch", 5, vec![0]),
            ("0", 7, vec![0]),
            ("build", 8, vec![0]),
            ("${BASE}", 3, vec![2, 3]),
        ]
    );
    assert_eq!(
        chain.links.last().unwrap().resolved_reference.as_deref(),
        Some("node:18")
    );
    assert_eq!(
        chain.links.last().unwrap().rule_id.as_deref(),
        Some("container.node.eol-21-and-older")
    );
    assert_eq!(
        chain.links.last().unwrap().base_os,
        Some(serde_json::json!("no-data"))
    );
    assert!(render_lineage_text(&result).contains("FROM ${BASE} → node:18 (Dockerfile:3)"));
    assert!(
        render_lineage_mermaid(&result)
            .unwrap()
            .starts_with("flowchart TD")
    );
    let internal = result
        .chains
        .iter()
        .find(|chain| chain.path == "app.Dockerfile")
        .unwrap();
    assert_eq!(
        internal.links[0]
            .producer
            .as_ref()
            .unwrap()
            .source
            .as_deref(),
        Some("https://github.com/acme/base")
    );
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn action_tree_reuses_cache_files() {
    let root = PayRoot::new(
        "action-cache",
        &[(
            ".github/workflows/ci.yml",
            "on: push\njobs:\n  a:\n    runs-on: ubuntu-latest\n    steps:\n      - uses: aaa/outer@v1\n",
        )],
    );
    let cache = root.0.join("cache");
    let mut api = CountingApi {
        actions: HashMap::from([
            (
                "aaa/outer".to_owned(),
                "runs:\n  using: composite\n  steps:\n    - uses: bbb/middle@v1\n".to_owned(),
            ),
            (
                "bbb/middle".to_owned(),
                "runs:\n  using: composite\n  steps:\n    - uses: actions/checkout@v2\n    - uses: ccc/old@v1\n".to_owned(),
            ),
            (
                "actions/checkout".to_owned(),
                "runs:\n  using: node12\n  main: index.js\n".to_owned(),
            ),
            (
                "ccc/old".to_owned(),
                "runs:\n  using: node16\n  main: index.js\n".to_owned(),
            ),
        ]),
        calls: Vec::new(),
    };
    let context = DetectorContext {
        root: root.path().to_owned(),
        scanned_at: None,
    };
    let first = action_tree_detector_analyze(
        &GitHubActionsDetector,
        &context,
        &ActionTreeSource::new(Some(cache.to_str().unwrap()), false),
        &mut api,
    )
    .unwrap();
    assert!(first.findings.len() >= 2);
    api.calls.clear();
    let second = action_tree_detector_analyze(
        &GitHubActionsDetector,
        &context,
        &ActionTreeSource::new(Some(cache.to_str().unwrap()), false),
        &mut api,
    )
    .unwrap();
    assert_eq!(
        serde_json::to_value(&first).unwrap(),
        serde_json::to_value(&second).unwrap()
    );
    assert!(
        !api.calls.iter().any(|path| path.contains("/contents/")),
        "cache should avoid action.yml downloads"
    );
}

struct CountingApi {
    actions: HashMap<String, String>,
    calls: Vec<String>,
}

impl ActionTreeApi for CountingApi {
    fn api_get(&mut self, path: &str) -> CoreResult<Option<serde_json::Value>> {
        self.calls.push(path.to_owned());
        let without_query = path.split('?').next().unwrap_or(path);
        let parts: Vec<&str> = without_query
            .split('/')
            .filter(|part| !part.is_empty())
            .collect();
        if parts.len() < 4 || parts[0] != "repos" {
            return Ok(None);
        }
        let key = format!("{}/{}", parts[1], parts[2]);
        let Some(action) = self.actions.get(&key) else {
            return Ok(None);
        };
        match parts[3] {
            "commits" => Ok(Some(serde_json::json!({"sha": "a".repeat(40)}))),
            "contents" if matches!(parts.last(), Some(&"action.yml" | &"action.yaml")) => Ok(Some(
                serde_json::json!({"content": encode_base64(action.as_bytes())}),
            )),
            _ => Ok(None),
        }
    }
}

fn encode_base64(bytes: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    for chunk in bytes.chunks(3) {
        let a = chunk[0];
        let b = chunk.get(1).copied().unwrap_or(0);
        let c = chunk.get(2).copied().unwrap_or(0);
        out.push(TABLE[(a >> 2) as usize] as char);
        out.push(TABLE[(((a & 3) << 4) | (b >> 4)) as usize] as char);
        out.push(if chunk.len() > 1 {
            TABLE[(((b & 15) << 2) | (c >> 6)) as usize] as char
        } else {
            '='
        });
        out.push(if chunk.len() > 2 {
            TABLE[(c & 63) as usize] as char
        } else {
            '='
        });
    }
    out
}

#[test]
fn job_deadlines_read_fixture_workflow_and_skip_filtered_scans() {
    let root = PayRoot::new(
        "deadlines",
        &[(
            ".github/workflows/ci.yml",
            "env:\n  OLD: \"16\"\njobs:\n  fine:\n    steps: []\n  old:\n    steps:\n      - with:\n          node-version: ${{ env.OLD }}\n  later:\n    steps: []\n",
        )],
    );
    let mut result: offing::types::ScanResult = serde_json::from_value(serde_json::json!({
        "schemaVersion": "offing.scan.v1",
        "root": root.path(),
        "scannedAt": "2026-12-28T00:00:00.000Z",
        "findings": [
            {
                "id": "Node 16", "ruleId": "Node 16", "detector": "github-actions",
                "title": "Node 16", "summary": "Node 16", "severity": "high",
                "confidence": "exact", "location": {"path": ".github/workflows/ci.yml", "line": 2},
                "deadline": "2024-04-30",
                "sources": [{"title": "source", "url": "https://example.com/eol", "accessedAt": "2026-12-01"}]
            },
            {
                "id": "Later", "ruleId": "Later", "detector": "github-actions",
                "title": "Later", "summary": "uses node (matrix: node=20).", "severity": "high",
                "confidence": "exact", "location": {"path": ".github/workflows/ci.yml", "line": 10},
                "deadline": "2027-06-01",
                "sources": [{"title": "source", "url": "https://example.com/eol", "accessedAt": "2026-12-01"}]
            }
        ],
        "diagnostics": []
    }))
    .unwrap();
    let jobs = with_job_deadlines(result.clone()).unwrap().jobs.unwrap();
    assert_eq!(
        jobs.iter()
            .map(|job| (job.job.as_str(), job.state, job.date.as_deref()))
            .collect::<Vec<_>>(),
        vec![
            (
                "old",
                offing::types::JobDeadlineState::Broken,
                Some("2024-04-30")
            ),
            (
                "later",
                offing::types::JobDeadlineState::Dated,
                Some("2027-06-01")
            ),
            ("fine", offing::types::JobDeadlineState::Undated, None),
        ]
    );
    result.selection = Some(offing::types::ScanSelection {
        only: Some(vec!["npm".into()]),
        exclude: None,
    });
    assert!(with_job_deadlines(result).unwrap().jobs.is_none());
}

#[test]
fn image_lifecycle_keeps_runtime_and_otp_rules() {
    let rules = offing::port::detectors::container::image_lifecycle::load_image_rules().unwrap();
    let image = offing::port::detectors::container::image_lifecycle::image_reference(
        "elixir:1.16.3-otp-26.2.5-alpine",
    )
    .unwrap();
    let result = image_lifecycle(&image, &rules).unwrap();
    let matches = offing::port::detectors::container::image_lifecycle::lifecycle_matches(&result);
    assert_eq!(matches.len(), 1);
    assert_eq!(
        matches[0].rule.get("id").and_then(|value| value.as_str()),
        Some("elixir.erlang.eol-26")
    );
    let _ = (JsError::error(""), fixture("container/README.md"));
}

#[test]
fn package_database_skips_empty_names_and_architectures() {
    struct MemorySource {
        entries: HashMap<String, Vec<u8>>,
    }
    impl PackageSource for MemorySource {
        fn path(&self, entry: &str) -> String {
            entry.to_owned()
        }
        fn bytes(&self, entry: &str) -> Option<Vec<u8>> {
            self.entries.get(entry).cloned()
        }
        fn list(&self, directory: &str) -> Option<Vec<String>> {
            (directory == "var/lib/dpkg").then(|| vec!["status".to_owned()])
        }
    }
    let source = MemorySource {
        entries: HashMap::from([(
            "var/lib/dpkg/status".to_owned(),
            b"Package:\nVersion: 1.0\nArchitecture:\n\nPackage: kept\nVersion: 2.0\nArchitecture: amd64\nStatus: install ok installed\n\nPackage: removed\nVersion: 3.0\nStatus: deinstall ok config-files\n".to_vec(),
        )]),
    };
    let packages = read_package_database(&source).unwrap().unwrap();
    assert_eq!(
        packages
            .installed
            .iter()
            .map(|package| {
                (
                    package.name.as_str(),
                    package.version.as_str(),
                    package.arch.as_deref(),
                )
            })
            .collect::<Vec<_>>(),
        vec![("kept", "2.0", Some("amd64"))]
    );
    assert!(packages.unread.is_empty());
}

#[test]
fn action_tree_scan_only_runs_the_base_detector() {
    let root = PayRoot::new(
        "action-scan",
        &[(
            ".github/workflows/ci.yml",
            "on: push\njobs:\n  a:\n    runs-on: ubuntu-latest\n    steps:\n      - uses: aaa/outer@v1\n",
        )],
    );
    let context = DetectorContext {
        root: root.path().to_owned(),
        scanned_at: None,
    };
    let direct = GitHubActionsDetector.scan(&context).unwrap();
    let mut api = CountingApi {
        actions: HashMap::from([(
            "aaa/outer".to_owned(),
            "runs:\n  using: composite\n  steps:\n    - uses: actions/checkout@v2\n".to_owned(),
        )]),
        calls: Vec::new(),
    };
    let scanned = action_tree_detector_scan(
        &GitHubActionsDetector,
        &context,
        &ActionTreeSource::new(None, true),
        &mut api,
    )
    .unwrap();
    assert_eq!(
        serde_json::to_value(&scanned).unwrap(),
        serde_json::to_value(&direct).unwrap()
    );
    assert!(api.calls.is_empty());
}

#[test]
fn chain_evidence_deduplicates_repeated_parent_edges() {
    let link0 = LineageLink {
        reference: "node:18".into(),
        resolved_reference: None,
        path: "Dockerfile".into(),
        line: 1,
        stage: None,
        repository: None,
        digest: None,
        parents: Vec::new(),
        relationship: "from".into(),
        status: "supported".into(),
        rule_id: None,
        deadline: None,
        reason: None,
        base_os: None,
        matching_tags: None,
        tag_lookup_incomplete: None,
        producer: None,
    };
    let link1 = LineageLink {
        reference: "node:20".into(),
        line: 2,
        parents: vec![0, 0],
        ..link0.clone()
    };
    let chain = ImageChain {
        image: "app:1.0".into(),
        path: "Dockerfile".into(),
        line: 1,
        stage: None,
        repository: None,
        links: vec![link0, link1],
        truncated: None,
    };
    assert_eq!(
        chain_evidence(&chain, 1),
        "Image lineage: app:1.0 → FROM node:18 (Dockerfile:1); FROM node:18 (Dockerfile:1) → FROM node:20 (Dockerfile:2)."
    );
}
