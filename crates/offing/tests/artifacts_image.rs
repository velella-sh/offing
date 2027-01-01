mod artifacts_common;

use std::io::Write;

use artifacts_common::{TempDir, assert_schema};
use flate2::Compression;
use flate2::write::GzEncoder;
use offing::port::image_scan::archive::read_archive;
use offing::port::image_scan::index::scan_image;
use offing::port::image_scan::input::ImageInput;
use offing::port::image_scan::inventory::{
    evidence_file, native_packages, npm_package, operating_system, python_package,
};
use serde_json::{Value, json};

fn tar(records: Vec<(&str, Vec<u8>, u8)>) -> Vec<u8> {
    let mut out = Vec::new();
    for (path, data, type_flag) in records {
        let mut header = [0u8; 512];
        let name = path.as_bytes();
        header[..name.len().min(100)].copy_from_slice(&name[..name.len().min(100)]);
        let mode = b"0000644\0";
        header[100..108].copy_from_slice(mode);
        header[108..116].copy_from_slice(b"0000000\0");
        header[116..124].copy_from_slice(b"0000000\0");
        let size = format!("{:011o}\0", data.len());
        header[124..136].copy_from_slice(size.as_bytes());
        header[136..148].copy_from_slice(b"00000000000\0");
        header[148..156].copy_from_slice(b"        ");
        header[156] = type_flag;
        header[257..263].copy_from_slice(b"ustar\0");
        header[263..265].copy_from_slice(b"00");
        let checksum: u32 = header.iter().map(|byte| *byte as u32).sum();
        let checksum_text = format!("{checksum:06o}\0 ");
        header[148..156].copy_from_slice(checksum_text.as_bytes());
        out.extend_from_slice(&header);
        out.extend_from_slice(&data);
        let padding = (512 - data.len() % 512) % 512;
        out.extend(std::iter::repeat_n(0u8, padding));
    }
    out.extend(std::iter::repeat_n(0u8, 1024));
    out
}

fn gzip_with(data: &[u8], compression: Compression) -> Vec<u8> {
    let mut encoder = GzEncoder::new(Vec::new(), compression);
    encoder.write_all(data).unwrap();
    encoder.finish().unwrap()
}

fn gzip(data: &[u8]) -> Vec<u8> {
    gzip_with(data, Compression::default())
}

fn noise(length: usize) -> Vec<u8> {
    let mut state: u32 = 0x1234_5678;
    (0..length)
        .map(|_| {
            state ^= state << 13;
            state ^= state >> 17;
            state ^= state << 5;
            (state & 0xff) as u8
        })
        .collect()
}

fn fixture(root: &TempDir) -> String {
    let request = br#"{"name":"request","version":"2.88.2"}"#.to_vec();
    let base = tar(vec![
        ("etc/os-release", b"ID=debian\nVERSION_ID=\"10\"\n".to_vec(), b'0'),
        ("usr/local/bin/node", b"inert test file".to_vec(), b'0'),
        ("app/node_modules/request/package.json", request.clone(), b'0'),
        ("old/node_modules/request/package.json", request.clone(), b'0'),
        ("opaque/node_modules/request/package.json", request.clone(), b'0'),
        (
            "var/lib/dpkg/status",
            b"Package: bash\nStatus: install ok installed\nVersion: 5.2.15-2\n\nPackage: omitted\nStatus: deinstall ok config-files\nVersion: 1\n".to_vec(),
            b'0',
        ),
    ]);
    let top = tar(vec![
        (
            "etc/os-release",
            b"ID=alpine\nVERSION_ID=\"3.18.12\"\n".to_vec(),
            b'0',
        ),
        ("old/.wh.node_modules", Vec::new(), b'0'),
        ("opaque/.wh..wh..opq", Vec::new(), b'0'),
        (
            "opaque/node_modules/ok/package.json",
            br#"{"name":"ok","version":"1.0.0"}"#.to_vec(),
            b'0',
        ),
        (
            "lib/apk/db/installed",
            b"P:busybox\nV:1.36.1-r1\n\nP:ignored\n".to_vec(),
            b'0',
        ),
        (
            "usr/lib/python3.11/site-packages/adal-1.dist-info/METADATA",
            b"Name: adal\nVersion: 1.2.7\n".to_vec(),
            b'0',
        ),
        (
            "usr/lib/python3.11/site-packages/bad.dist-info/METADATA",
            b"Name: bad name\nVersion: 1\n".to_vec(),
            b'0',
        ),
        (
            "app/node_modules/bad/package.json",
            b"not JSON".to_vec(),
            b'0',
        ),
    ]);
    let config = json!({
        "os": "linux",
        "config": { "Env": ["NODE_VERSION=22.0.0", false, "NODE_VERSION=18.20.8"] }
    });
    let manifest = json!([{ "Config": "config.json", "Layers": ["base.tar", "top.tar"] }]);
    let outer = tar(vec![
        (
            "manifest.json",
            serde_json::to_vec(&manifest).unwrap(),
            b'0',
        ),
        ("config.json", serde_json::to_vec(&config).unwrap(), b'0'),
        ("top.tar", gzip(&top), b'0'),
        ("base.tar", base, b'0'),
    ]);
    let archive = root.path().join("fixture.tar.gz");
    std::fs::write(&archive, gzip(&outer)).unwrap();
    archive.to_string_lossy().into_owned()
}

#[test]
fn image_scan_reads_gzip_archives_layers_whiteouts_and_lifecycle_data() {
    let root = TempDir::new("image");
    let _archive = fixture(&root);
    let result = scan_image(
        &ImageInput {
            target: "fixture.tar.gz".into(),
            pull: false,
        },
        Some(&root.text()),
        false,
    )
    .unwrap();
    let image = result.image.as_ref().unwrap();
    let observed: Vec<(&str, &str, &str)> = image
        .components
        .iter()
        .filter(|component| {
            format!("{:?}", component.kind) == "Os" || format!("{:?}", component.kind) == "Runtime"
        })
        .map(|component| {
            (
                component.purl.as_str(),
                component.version.as_str(),
                match component.status {
                    offing::types::ImageComponentStatus::Affected => "affected",
                    offing::types::ImageComponentStatus::NotAffected => "not-affected",
                    offing::types::ImageComponentStatus::NoData => "no-data",
                },
            )
        })
        .collect();
    assert_eq!(
        observed,
        [
            ("pkg:generic/alpine", "3.18.12", "affected"),
            ("pkg:generic/nodejs", "18.20.8", "affected")
        ]
    );
    assert_eq!(
        image
            .components
            .iter()
            .filter(|component| component.purl == "pkg:npm/request")
            .count(),
        1
    );
    for purl in [
        "pkg:apk/alpine/busybox",
        "pkg:deb/alpine/bash",
        "pkg:pypi/adal",
        "pkg:npm/ok",
    ] {
        assert!(
            image
                .components
                .iter()
                .any(|component| component.purl == purl),
            "{purl}"
        );
    }
    let finding = result
        .findings
        .iter()
        .find(|finding| finding.rule_id == "npm.package.request.deprecated")
        .unwrap();
    assert_eq!(
        finding.location.path,
        "app/node_modules/request/package.json"
    );
    assert_eq!(finding.location.json_pointer.as_deref(), Some("/version"));
    assert!(finding.sources[0].url.starts_with("https://"));
    assert_eq!(result.coverage.as_ref().unwrap().ecosystems, ["image"]);
    assert!(
        result
            .data
            .as_ref()
            .is_some_and(|data| !data.version.is_empty())
    );
    assert_eq!(result.diagnostics.len(), 0);
    assert_schema(
        "scan.v1.schema.json",
        &serde_json::to_value(&result).unwrap(),
    );
}

#[test]
fn image_scan_reports_an_empty_image_and_rejects_unsafe_inputs() {
    let root = TempDir::new("image-empty");
    let empty = tar(vec![
        (
            "manifest.json",
            br#"[{"Config":"config.json","Layers":[]}]"#.to_vec(),
            b'0',
        ),
        ("config.json", br#"{"os":"linux"}"#.to_vec(), b'0'),
    ]);
    root.write_bytes("empty.tar", &empty);
    let result = scan_image(
        &ImageInput {
            target: "empty.tar".into(),
            pull: false,
        },
        Some(&root.text()),
        false,
    )
    .unwrap();
    let image = result.image.unwrap();
    assert!(image.components.is_empty());
    assert!(result.findings.is_empty());
    assert!(
        result
            .diagnostics
            .iter()
            .any(|line| line.contains("No supported OS, runtime or package metadata"))
    );

    let error = scan_image(
        &ImageInput {
            target: root.text(),
            pull: false,
        },
        Some(&root.text()),
        false,
    )
    .unwrap_err();
    assert!(
        error.message.contains("regular image archive"),
        "{}",
        error.message
    );
    let error = scan_image(
        &ImageInput {
            target: "image:--help".into(),
            pull: false,
        },
        Some(&root.text()),
        false,
    )
    .unwrap_err();
    assert!(error.message.contains("literal Docker image reference"));
    let error = scan_image(
        &ImageInput {
            target: "fixture.tar".into(),
            pull: true,
        },
        Some(&root.text()),
        false,
    )
    .unwrap_err();
    assert!(error.message.contains("pulling requires"));

    let cases: [(&str, Vec<u8>, &str); 4] = [
        (
            "bad.json",
            tar(vec![("manifest.json", b"[]".to_vec(), b'0')]),
            "exactly one",
        ),
        (
            "bad.json",
            tar(vec![
                (
                    "manifest.json",
                    br#"[{"Config":"config.json","Layers":[]}]"#.to_vec(),
                    b'0',
                ),
                ("config.json", br#"{"os":"windows"}"#.to_vec(), b'0'),
            ]),
            "Linux image",
        ),
        (
            "bad.json",
            tar(vec![
                (
                    "manifest.json",
                    br#"[{"Config":"config.json","Layers":["base.tar"]}]"#.to_vec(),
                    b'0',
                ),
                ("config.json", br#"{"os":"linux"}"#.to_vec(), b'0'),
            ]),
            "Missing image layer",
        ),
        (
            "bad.json",
            tar(vec![("other.json", b"{}".to_vec(), b'0')]),
            "Missing manifest",
        ),
    ];
    for (name, bytes, message) in &cases {
        root.write_bytes(name, bytes);
        let error = scan_image(
            &ImageInput {
                target: name.to_string(),
                pull: false,
            },
            Some(&root.text()),
            false,
        )
        .unwrap_err();
        assert!(error.message.contains(message), "{}", error.message);
    }
    let unsafe_archive = tar(vec![("../manifest.json", br#"[]"#.to_vec(), b'0')]);
    root.write_bytes("unsafe.tar", &unsafe_archive);
    let error = scan_image(
        &ImageInput {
            target: "unsafe.tar".into(),
            pull: false,
        },
        Some(&root.text()),
        false,
    )
    .unwrap_err();
    assert!(
        error.message.contains("Unsafe image archive path"),
        "{}",
        error.message
    );

    let outside = fixture(&root);
    let other = TempDir::new("other-root");
    let error = scan_image(
        &ImageInput {
            target: outside,
            pull: false,
        },
        Some(&other.text()),
        true,
    )
    .unwrap_err();
    assert!(
        error.message.contains("inside the scan root"),
        "{}",
        error.message
    );
}

#[test]
fn archive_reader_rejects_malformed_or_oversized_pax_headers() {
    let root = TempDir::new("image-archive-pax");
    let cases: [(&str, Vec<u8>, &str); 3] = [
        (
            "bad-pax.tar",
            tar(vec![("pax", b"1 a=b\n".to_vec(), b'x')]),
            "Malformed PAX header",
        ),
        (
            "bad-utf8-pax.tar",
            tar(vec![(
                "pax",
                vec![b'7', b' ', b'a', b'=', 0xff, 0xff, b'\n'],
                b'x',
            )]),
            "Malformed PAX header",
        ),
        (
            "huge-pax.tar",
            tar(vec![("pax", vec![0u8; 65_537], b'x')]),
            "metadata exceeds the size limit",
        ),
    ];
    for (name, bytes, message) in cases {
        root.write_bytes(name, &bytes);
        let path = root.path().join(name);
        let error = read_archive(path.to_str().unwrap()).unwrap_err();
        assert!(error.message.contains(message), "{}", error.message);
    }
}

#[test]
fn archive_reader_streams_and_enforces_decompression_ratio() {
    let root = TempDir::new("image-ratio");
    const BOMB_BYTES: usize = 8 * 1024 * 1024;
    let bomb_tar = tar(vec![("blob", vec![0u8; BOMB_BYTES], b'0')]);

    root.write_bytes("bomb.tar.gz", &gzip_with(&bomb_tar, Compression::best()));
    let error = read_archive(root.path().join("bomb.tar.gz").to_str().unwrap()).unwrap_err();
    assert!(
        error.message.contains("max decompression ratio exceeded"),
        "{}",
        error.message
    );

    let outer = tar(vec![
        (
            "manifest.json",
            br#"[{"Config":"config.json","Layers":["layer.tar"]}]"#.to_vec(),
            b'0',
        ),
        ("config.json", br#"{"os":"linux"}"#.to_vec(), b'0'),
        ("layer.tar", gzip_with(&bomb_tar, Compression::best()), b'0'),
    ]);
    root.write_bytes("nested.tar", &outer);
    let error = read_archive(root.path().join("nested.tar").to_str().unwrap()).unwrap_err();
    assert!(
        error.message.contains("max decompression ratio exceeded"),
        "{}",
        error.message
    );
}

#[test]
fn archive_reader_accepts_large_compressible_stream_with_incompressible_tail() {
    let root = TempDir::new("image-ratio-window");
    let layer_tar = tar(vec![
        ("zeros", vec![0u8; 36 * 1024 * 1024], b'0'),
        ("noise", noise(128 * 1024), b'0'),
    ]);
    let layer_gz = gzip_with(&layer_tar, Compression::best());

    let outer = tar(vec![
        (
            "manifest.json",
            br#"[{"Config":"config.json","Layers":["layer.tar"]}]"#.to_vec(),
            b'0',
        ),
        ("config.json", br#"{"os":"linux"}"#.to_vec(), b'0'),
        ("layer.tar", layer_tar, b'0'),
    ]);
    root.write_bytes("outer.tar.gz", &gzip_with(&outer, Compression::best()));
    drop(outer);
    let outer = root.path().join("outer.tar.gz");
    let contents = read_archive(outer.to_str().unwrap()).unwrap();
    assert_eq!(contents.config["os"], "linux");

    let nested = tar(vec![
        (
            "manifest.json",
            br#"[{"Config":"config.json","Layers":["layer.tar"]}]"#.to_vec(),
            b'0',
        ),
        ("config.json", br#"{"os":"linux"}"#.to_vec(), b'0'),
        ("layer.tar", layer_gz, b'0'),
    ]);
    root.write_bytes("nested.tar", &nested);
    let nested = root.path().join("nested.tar");
    let contents = read_archive(nested.to_str().unwrap()).unwrap();
    assert_eq!(contents.config["os"], "linux");
}

#[test]
fn image_inventory_observations_match_the_baseline_shapes() {
    let mut files = indexmap::IndexMap::new();
    files.insert(
        "etc/os-release".to_owned(),
        "ID=debian\nVERSION_ID=\"10\"\n".to_owned(),
    );
    let os = operating_system(&files);
    assert_eq!(os.len(), 1);
    assert_eq!(os[0].purl, "pkg:generic/debian");
    assert_eq!(os[0].version, "10");
    assert_eq!(os[0].location.path, "etc/os-release");
    assert_eq!(os[0].location.line, Some(2.0));

    let npm = npm_package(
        "app/node_modules/request/package.json",
        r#"{"name":"request","version":"2.88.2"}"#,
    );
    assert_eq!(npm[0].purl, "pkg:npm/request");
    assert_eq!(npm[0].location.json_pointer.as_deref(), Some("/version"));
    let scoped = npm_package(
        "node_modules/@scope/pkg/package.json",
        r#"{"name":"@scope/pkg","version":"1.0.0"}"#,
    );
    assert_eq!(scoped[0].purl, "pkg:npm/%40scope/pkg");

    let python = python_package(
        "usr/lib/python3.11/site-packages/adal-1.dist-info/METADATA",
        "Name: adal\nVersion: 1.2.7\n\nSummary: x\n",
    );
    assert_eq!(python[0].purl, "pkg:pypi/adal");
    assert_eq!(python[0].version, "1.2.7");
    assert_eq!(python[0].location.line, Some(2.0));

    let native = native_packages(
        "var/lib/dpkg/status",
        "Package: bash\nStatus: install ok installed\nVersion: 5.2.15-2\n\nPackage: omitted\nStatus: deinstall ok config-files\nVersion: 1\n",
        true,
        Some("debian"),
    );
    assert_eq!(native[0].purl, "pkg:deb/debian/bash");
    assert!(
        native
            .iter()
            .all(|item| item.purl != "pkg:deb/debian/omitted")
    );
    assert!(evidence_file("etc/os-release"));
    assert!(evidence_file("node_modules/request/package.json"));
    assert!(evidence_file(
        "usr/lib/python3.11/site-packages/x.dist-info/METADATA"
    ));
    assert!(!evidence_file("app/index.js"));

    let config: Value = json!({
        "os": "linux",
        "config": { "Env": ["NODE_VERSION=22.0.0", false, "NODE_VERSION=18.20.8"] }
    });
    let mut files = indexmap::IndexMap::new();
    files.insert("usr/local/bin/node".to_owned(), String::new());
    let runtimes = offing::port::image_scan::inventory::runtimes(&config, &files);
    assert_eq!(runtimes.len(), 1);
    assert_eq!(runtimes[0].version, "18.20.8");
    assert_eq!(
        runtimes[0].location.json_pointer.as_deref(),
        Some("/config/Env/2")
    );
}
