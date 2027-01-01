//! Port of `src/engine/detect.ts`.

use std::collections::{HashSet, VecDeque};
use std::sync::OnceLock;

use fancy_regex::Regex;
use indexmap::IndexMap;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};

use crate::port::collation::locale_compare;
use crate::port::detector_inputs::{declares_input, trim_trailing_slashes};
use crate::port::engine::discover::{is_skipped_scan_directory, join_path, resolve_path};
use crate::port::forecast_version::cache_finding_version;
use crate::port::required::{CoreResult, JsError};
use crate::port::scan_cache::ScanCache;
use crate::port::sdk::{DETECTOR_API_VERSION, assert_detector_compatible};
use crate::types::{
    Confidence, DetectorAnalysis, DetectorContext, DetectorFinding, DetectorInputs, ScanFileSystem,
    UnclassifiedReference,
};

/// Lockfiles whose entries are resolved versions rather than declarations.
fn lockfile_pattern() -> &'static Regex {
    static PATTERN: OnceLock<Regex> = OnceLock::new();
    PATTERN.get_or_init(|| {
        Regex::new(r"(?i)(^|[-.])(lock|lockfile)(\.[a-z]+)?$|\.lock$|^(go\.sum|pubspec\.lock|packages\.lock\.json|gemfile\.lock|composer\.lock|cargo\.lock|poetry\.lock|uv\.lock|pipfile\.lock|npm-shrinkwrap\.json)$").expect("valid lockfile pattern")
    })
}

/// Detectors whose findings depend on relationships between files.
pub const CROSS_FILE_DETECTORS: [&str; 16] = [
    "npm",
    "python",
    "go",
    "rust",
    "java",
    "dotnet",
    "php",
    "ruby",
    "swift",
    "dart",
    "scala",
    "elixir",
    "android",
    "cpp",
    "database",
    "container",
];

/// Shared detector boundary for the engine port. Adapters wrap concrete detectors; tests inject stubs.
pub trait EngineDetector {
    fn api_version(&self) -> &str {
        DETECTOR_API_VERSION
    }
    fn id(&self) -> &str;
    fn version(&self) -> Option<&str> {
        None
    }
    /// The source text or stable code identifier hashed into the detector version.
    fn code(&self) -> &str {
        ""
    }
    fn inputs(&self) -> Option<&DetectorInputs> {
        None
    }
    fn scan(&self, context: &DetectorContext) -> CoreResult<Vec<DetectorFinding>>;
    fn analyze(&self, _context: &DetectorContext) -> Option<CoreResult<DetectorAnalysis>> {
        None
    }
}

/// A detector's output after the engine has attributed it to that detector.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct DetectorResult {
    pub findings: Vec<Value>,
    pub unclassified: Vec<UnclassifiedReference>,
}

/// Checks whether caching should be disabled for a detector.
pub fn should_disable_cache_for_detector(detector: &dyn EngineDetector) -> bool {
    let Some(inputs) = detector.inputs() else {
        return true;
    };
    inputs.directories.as_ref().is_some_and(|directories| {
        directories
            .iter()
            .any(|directory| is_skipped_scan_directory(&trim_trailing_slashes(directory)))
    })
}

/// What a finding is worth when its detector did not say.
pub fn default_confidence(finding: &DetectorFinding) -> CoreResult<Confidence> {
    if let Some(confidence) = finding.confidence {
        return Ok(confidence);
    }
    let trimmed = finding.location.path.trim_end_matches('/');
    let base = if trimmed.is_empty() {
        ""
    } else {
        trimmed.rsplit_once('/').map_or(trimmed, |(_, base)| base)
    };
    let inferred = lockfile_pattern().is_match(base).unwrap_or(false);
    Ok(if inferred {
        Confidence::InferredFromLock
    } else {
        Confidence::Exact
    })
}

/// The hash of a detector's code, so a code change invalidates its cached results.
pub fn detector_code(detector: &dyn EngineDetector) -> CoreResult<String> {
    crate::port::scan_cache::compute_file_hash(&Value::String(detector.code().to_owned()))
}

/// The version the engine records for a detector: its declared version and a hash of its code.
pub fn detector_version(detector: &dyn EngineDetector) -> CoreResult<String> {
    let version = detector.version().unwrap_or(detector.api_version());
    Ok(format!("{version}:{}", detector_code(detector)?))
}

/// Basename and extension lookup built once per scan from the repository file list.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RepoFileIndex {
    pub by_base_name: IndexMap<String, Vec<String>>,
    pub by_extension: IndexMap<String, Vec<String>>,
    pub all: Vec<String>,
}

/// Builds basename and extension indexes so each detector can resolve its inputs quickly.
pub fn build_repo_file_index(repo_files: &[String]) -> RepoFileIndex {
    let mut by_base_name: IndexMap<String, Vec<String>> = IndexMap::new();
    let mut by_extension: IndexMap<String, Vec<String>> = IndexMap::new();
    for path in repo_files {
        let normalized = path.replace('\\', "/");
        let base = normalized
            .rsplit('/')
            .next()
            .unwrap_or(&normalized)
            .to_lowercase();
        by_base_name
            .entry(base.clone())
            .or_default()
            .push(normalized.clone());
        if let Some(dot) = base.rfind('.')
            && dot > 0
        {
            let extension = base[dot..].to_owned();
            by_extension.entry(extension).or_default().push(normalized);
        }
    }
    RepoFileIndex {
        by_base_name,
        by_extension,
        all: repo_files.to_vec(),
    }
}

pub struct DetectOptions<'a> {
    pub context: DetectorContext,
    pub root: String,
    pub repo_files: Vec<String>,
    pub cache: &'a mut ScanCache,
    pub file_system: &'a dyn ScanFileSystem,
    pub data_version: String,
    pub no_cache: bool,
    pub get_file_hash: &'a mut dyn FnMut(&str) -> CoreResult<String>,
    pub file_index: Option<RepoFileIndex>,
}

fn empty_result() -> DetectorResult {
    DetectorResult::default()
}

fn parse_manifest_findings(manifest: &Value) -> CoreResult<Vec<Value>> {
    Ok(manifest
        .get("findings")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default())
}

fn parse_manifest_unclassified(manifest: &Value) -> CoreResult<Vec<UnclassifiedReference>> {
    let Some(items) = manifest.get("unclassified").and_then(Value::as_array) else {
        return Ok(Vec::new());
    };
    items
        .iter()
        .cloned()
        .map(|value| {
            serde_json::from_value(value).map_err(|error| {
                JsError::error(format!("invalid cached unclassified reference: {error}"))
            })
        })
        .collect()
}

fn manifest_result(manifest: &Value) -> CoreResult<DetectorResult> {
    Ok(DetectorResult {
        findings: parse_manifest_findings(manifest)?,
        unclassified: parse_manifest_unclassified(manifest)?,
    })
}

/// Runs every detector; results come back in the order the detectors were given.
pub fn detect_all(
    detectors: &[&dyn EngineDetector],
    options: &mut DetectOptions<'_>,
) -> CoreResult<Vec<DetectorResult>> {
    if options.file_index.is_none() {
        options.file_index = Some(build_repo_file_index(&options.repo_files));
    }
    let mut results = Vec::with_capacity(detectors.len());
    for detector in detectors {
        results.push(detect_one(*detector, options)?);
    }
    Ok(results)
}

/// Reuse only detector manifests whose current inputs are byte-for-byte identical.
pub fn read_current_detections(
    detectors: &[&dyn EngineDetector],
    options: &mut DetectOptions<'_>,
) -> CoreResult<Option<Vec<DetectorResult>>> {
    options.file_index = Some(build_repo_file_index(&options.repo_files));
    let mut results = Vec::new();
    for detector in detectors {
        if should_disable_cache_for_detector(*detector) {
            continue;
        }
        let files = input_files(*detector, options);
        if files.is_empty() {
            results.push(empty_result());
            continue;
        }
        let version = detector_version(*detector)?;
        let manifest = options.cache.get_detector_manifest(
            &options.root,
            detector.id(),
            &version,
            &options.data_version,
        )?;
        let Some(manifest) = manifest else {
            return Ok(None);
        };
        let live = describe_files(&files, options)?;
        if !content_hashes_match(&manifest, &live)? {
            return Ok(None);
        }
        results.push(manifest_result(&manifest)?);
    }
    Ok(Some(results))
}

fn detect_one(
    detector: &dyn EngineDetector,
    options: &mut DetectOptions<'_>,
) -> CoreResult<DetectorResult> {
    let compatibility = json!({
        "apiVersion": detector.api_version(),
        "id": detector.id(),
        "scan": {"$function": true},
    });
    assert_detector_compatible(&compatibility)?;
    if options.no_cache || should_disable_cache_for_detector(detector) {
        return analyze_detector(detector, &options.context);
    }
    let files = input_files(detector, options);
    if detector.inputs().is_some() && files.is_empty() {
        return Ok(empty_result());
    }
    let version = detector_version(detector)?;
    let manifest = options.cache.get_detector_manifest(
        &options.root,
        detector.id(),
        &version,
        &options.data_version,
    )?;
    if let Some(manifest) = &manifest
        && fingerprints_match(manifest, &files, options)?
    {
        return manifest_result(manifest);
    }
    let descriptors = describe_files(&files, options)?;
    if let Some(manifest) = &manifest
        && content_hashes_match(manifest, &descriptors)?
    {
        return manifest_result(manifest);
    }
    if CROSS_FILE_DETECTORS.contains(&detector.id()) {
        detect_across_files(detector, options, &descriptors, &version)
    } else {
        detect_per_file(detector, options, &descriptors, &version)
    }
}

fn collect_named_inputs(
    names: &[String],
    index: &RepoFileIndex,
    matched: &mut HashSet<String>,
) -> CoreResult<()> {
    for name in names {
        if name.contains('*') {
            let inputs = DetectorInputs {
                file_names: Some(vec![name.clone()]),
                extensions: None,
                directories: None,
                source_extensions: None,
            };
            for path in &index.all {
                if declares_input(&inputs, path)? {
                    matched.insert(path.clone());
                }
            }
            continue;
        }
        if let Some(paths) = index.by_base_name.get(&name.to_lowercase()) {
            for path in paths {
                matched.insert(path.clone());
            }
        }
    }
    Ok(())
}

fn collect_extension_inputs(
    extensions: &[String],
    index: &RepoFileIndex,
    matched: &mut HashSet<String>,
) {
    for extension in extensions {
        if let Some(paths) = index.by_extension.get(&extension.to_lowercase()) {
            for path in paths {
                matched.insert(path.clone());
            }
        }
    }
}

fn collect_directory_inputs(
    directories: &[String],
    index: &RepoFileIndex,
    matched: &mut HashSet<String>,
) -> CoreResult<()> {
    for directory in directories {
        let inputs = DetectorInputs {
            file_names: None,
            extensions: None,
            directories: Some(vec![directory.clone()]),
            source_extensions: None,
        };
        for path in &index.all {
            if declares_input(&inputs, path)? {
                matched.insert(path.clone());
            }
        }
    }
    Ok(())
}

fn collect_input_paths(
    inputs: &DetectorInputs,
    index: &RepoFileIndex,
    matched: &mut HashSet<String>,
) -> CoreResult<()> {
    collect_named_inputs(inputs.file_names.as_deref().unwrap_or(&[]), index, matched)?;
    let mut extensions = inputs.extensions.clone().unwrap_or_default();
    extensions.extend(inputs.source_extensions.clone().unwrap_or_default());
    collect_extension_inputs(&extensions, index, matched);
    collect_directory_inputs(inputs.directories.as_deref().unwrap_or(&[]), index, matched)
}

/// The detector's input files, sorted so cache keys stay deterministic.
pub fn input_files(detector: &dyn EngineDetector, options: &DetectOptions<'_>) -> Vec<String> {
    let fallback;
    let index = match options.file_index.as_ref() {
        Some(index) => index,
        None => {
            fallback = build_repo_file_index(&options.repo_files);
            &fallback
        }
    };
    let Some(inputs) = detector.inputs() else {
        let mut all = index.all.clone();
        all.sort_by(|left, right| locale_compare(left, right));
        return all;
    };
    let mut matched = HashSet::new();
    if collect_input_paths(inputs, index, &mut matched).is_err() {
        return Vec::new();
    }
    let mut paths: Vec<String> = matched.into_iter().collect();
    paths.sort_by(|left, right| locale_compare(left, right));
    paths
}

fn describe_fingerprints(files: &[String], options: &DetectOptions<'_>) -> Vec<Option<Value>> {
    files
        .iter()
        .map(|path| {
            let absolute = join_path(&options.root, path);
            options.file_system.stat(&absolute).ok().map(|info| {
                json!({
                    "path": path,
                    "size": info.size,
                    "mtimeMs": info.mtime_ms,
                })
            })
        })
        .collect()
}

/// True when recorded size/mtime fingerprints still match the live tree.
pub fn fingerprints_equal(recorded: &[Value], live: &[Option<Value>]) -> bool {
    if recorded.len() != live.len() {
        return false;
    }
    let finite = recorded.iter().all(|file| {
        file.get("size")
            .and_then(Value::as_f64)
            .is_some_and(f64::is_finite)
            && file
                .get("mtimeMs")
                .and_then(Value::as_f64)
                .is_some_and(f64::is_finite)
    });
    if !finite {
        return false;
    }
    recorded.iter().enumerate().all(|(index, file)| {
        let Some(Some(current)) = live.get(index) else {
            return false;
        };
        let same_path =
            file.get("path").and_then(Value::as_str) == current.get("path").and_then(Value::as_str);
        let same_size =
            file.get("size").and_then(Value::as_f64) == current.get("size").and_then(Value::as_f64);
        let same_mtime = file.get("mtimeMs").and_then(Value::as_f64)
            == current.get("mtimeMs").and_then(Value::as_f64);
        same_path && same_size && same_mtime
    })
}

fn fingerprints_match(
    manifest: &Value,
    files: &[String],
    options: &DetectOptions<'_>,
) -> CoreResult<bool> {
    let recorded = manifest
        .get("files")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    Ok(fingerprints_equal(
        &recorded,
        &describe_fingerprints(files, options),
    ))
}

fn describe_files(files: &[String], options: &mut DetectOptions<'_>) -> CoreResult<Vec<Value>> {
    let mut descriptors = Vec::with_capacity(files.len());
    for path in files {
        let hash = (options.get_file_hash)(path)?;
        let absolute = join_path(&options.root, path);
        let (size, mtime) = options
            .file_system
            .stat(&absolute)
            .map(|info| (info.size as f64, info.mtime_ms))
            .unwrap_or((-1.0, -1.0));
        let mut object = Map::new();
        object.insert("path".into(), Value::String(path.clone()));
        object.insert("hash".into(), Value::String(hash));
        object.insert(
            "size".into(),
            serde_json::Number::from_f64(size)
                .map(Value::Number)
                .unwrap_or(Value::Null),
        );
        object.insert(
            "mtimeMs".into(),
            serde_json::Number::from_f64(mtime)
                .map(Value::Number)
                .unwrap_or(Value::Null),
        );
        descriptors.push(Value::Object(object));
    }
    Ok(descriptors)
}

/// True when every recorded content hash still matches.
pub fn content_hashes_equal(recorded: &[Value], live: &[Value]) -> bool {
    if recorded.len() != live.len() {
        return false;
    }
    recorded.iter().enumerate().all(|(index, file)| {
        let Some(current) = live.get(index) else {
            return false;
        };
        file.get("path").and_then(Value::as_str) == current.get("path").and_then(Value::as_str)
            && file.get("hash").and_then(Value::as_str)
                == current.get("hash").and_then(Value::as_str)
    })
}

fn content_hashes_match(manifest: &Value, descriptors: &[Value]) -> CoreResult<bool> {
    let recorded = manifest
        .get("files")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    Ok(content_hashes_equal(&recorded, descriptors))
}

fn analyze_detector(
    detector: &dyn EngineDetector,
    context: &DetectorContext,
) -> CoreResult<DetectorResult> {
    let analysis = match detector.analyze(context) {
        Some(result) => result?,
        None => DetectorAnalysis {
            findings: detector.scan(context)?,
            unclassified: Vec::new(),
        },
    };
    attribute(detector, &analysis)
}

/// Attributes a detector's findings and unclassified references to that detector.
pub fn attribute(
    detector: &dyn EngineDetector,
    analysis: &DetectorAnalysis,
) -> CoreResult<DetectorResult> {
    let mut findings = Vec::with_capacity(analysis.findings.len());
    for finding in &analysis.findings {
        let confidence = default_confidence(finding)?;
        let detection =
            serde_json::to_value(finding).map_err(|error| JsError::error(error.to_string()))?;
        let mut attributed = match detection.clone() {
            Value::Object(map) => map,
            _ => Map::new(),
        };
        attributed.insert("detector".into(), Value::String(detector.id().to_owned()));
        attributed.insert(
            "confidence".into(),
            serde_json::to_value(confidence).map_err(|error| JsError::error(error.to_string()))?,
        );
        let carried = cache_finding_version(&Value::Object(attributed), &detection)?;
        findings.push(carried);
    }
    let unclassified = analysis
        .unclassified
        .iter()
        .map(|reference| UnclassifiedReference {
            detector: detector.id().to_owned(),
            component: reference.component.clone(),
            reference: reference.reference.clone(),
            reason: reference.reason.clone(),
            location: reference.location.clone(),
        })
        .collect();
    Ok(DetectorResult {
        findings,
        unclassified,
    })
}

fn detect_across_files(
    detector: &dyn EngineDetector,
    options: &mut DetectOptions<'_>,
    descriptors: &[Value],
    version: &str,
) -> CoreResult<DetectorResult> {
    let result = analyze_detector(detector, &options.context)?;
    cache_files(detector, options, version, descriptors, &result)?;
    let manifest = json!({
        "detectorId": detector.id(),
        "detectorVersion": version,
        "dataVersion": options.data_version,
        "files": descriptors,
        "findings": result.findings,
        "unclassified": result.unclassified,
    });
    options
        .cache
        .set_detector_manifest(&options.root, &manifest)?;
    Ok(result)
}

fn detect_per_file(
    detector: &dyn EngineDetector,
    options: &mut DetectOptions<'_>,
    descriptors: &[Value],
    version: &str,
) -> CoreResult<DetectorResult> {
    let (cached, changed) = read_cached_files(detector, options, version, descriptors)?;
    let fresh = if changed.is_empty() {
        None
    } else if changed.len() == descriptors.len() {
        Some(analyze_detector(detector, &options.context)?)
    } else {
        Some(analyze_subset(detector, options, &changed)?)
    };
    if let Some(fresh_result) = &fresh {
        cache_files(detector, options, version, &changed, fresh_result)?;
    }
    let result = match &fresh {
        None => cached,
        Some(fresh_result) => merge_results(&cached, fresh_result),
    };
    let manifest = json!({
        "detectorId": detector.id(),
        "detectorVersion": version,
        "dataVersion": options.data_version,
        "files": descriptors,
        "findings": result.findings,
        "unclassified": result.unclassified,
    });
    options
        .cache
        .set_detector_manifest(&options.root, &manifest)?;
    Ok(result)
}

fn read_cached_files(
    detector: &dyn EngineDetector,
    options: &mut DetectOptions<'_>,
    version: &str,
    descriptors: &[Value],
) -> CoreResult<(DetectorResult, Vec<Value>)> {
    let mut cached = empty_result();
    let mut changed = Vec::new();
    for descriptor in descriptors {
        let path = descriptor.get("path").and_then(Value::as_str).unwrap_or("");
        let hash = descriptor.get("hash").and_then(Value::as_str).unwrap_or("");
        let input = json!({
            "filePath": path,
            "fileHash": hash,
            "detectorId": detector.id(),
            "detectorVersion": version,
            "dataVersion": options.data_version,
        });
        match options.cache.get(&input)? {
            None => changed.push(descriptor.clone()),
            Some(entry) => {
                cached.findings.extend(parse_manifest_findings(&entry)?);
                cached
                    .unclassified
                    .extend(parse_manifest_unclassified(&entry)?);
            }
        }
    }
    Ok((cached, changed))
}

fn analyze_subset(
    detector: &dyn EngineDetector,
    options: &mut DetectOptions<'_>,
    changed: &[Value],
) -> CoreResult<DetectorResult> {
    let temp_root = options
        .file_system
        .make_temporary_directory("offing-scan-")
        .map_err(|error| JsError::error(error.to_string()))?;
    let outcome = (|| -> CoreResult<DetectorResult> {
        for descriptor in changed {
            let path = descriptor.get("path").and_then(Value::as_str).unwrap_or("");
            let source = resolve_path(&join_path(&options.root, path));
            let destination = join_path(&temp_root, path);
            options
                .file_system
                .copy(&source, &destination)
                .map_err(|error| JsError::error(error.to_string()))?;
        }
        let context = DetectorContext {
            root: temp_root.clone(),
            scanned_at: options.context.scanned_at.clone(),
        };
        analyze_detector(detector, &context)
    })();
    let _ = options.file_system.remove(&temp_root);
    outcome
}

fn cache_files(
    detector: &dyn EngineDetector,
    options: &mut DetectOptions<'_>,
    version: &str,
    descriptors: &[Value],
    result: &DetectorResult,
) -> CoreResult<()> {
    for descriptor in descriptors {
        let path = descriptor.get("path").and_then(Value::as_str).unwrap_or("");
        let hash = descriptor.get("hash").and_then(Value::as_str).unwrap_or("");
        let findings: Vec<Value> = result
            .findings
            .iter()
            .filter(|finding| {
                finding.pointer("/location/path").and_then(Value::as_str) == Some(path)
            })
            .cloned()
            .collect();
        let unclassified: Vec<&UnclassifiedReference> = result
            .unclassified
            .iter()
            .filter(|reference| reference.location.path == path)
            .collect();
        let entry = json!({
            "filePath": path,
            "fileHash": hash,
            "detectorId": detector.id(),
            "detectorVersion": version,
            "dataVersion": options.data_version,
            "findings": findings,
            "unclassified": unclassified,
        });
        options.cache.set(&entry)?;
    }
    Ok(())
}

fn merge_results(first: &DetectorResult, second: &DetectorResult) -> DetectorResult {
    let mut findings = first.findings.clone();
    findings.extend(second.findings.clone());
    let mut unclassified = first.unclassified.clone();
    unclassified.extend(second.unclassified.clone());
    DetectorResult {
        findings,
        unclassified,
    }
}

/// A bounded cache of file hashes shared between detectors for one scan.
pub struct FileHashReader {
    root: String,
    hashes: IndexMap<String, String>,
    order: VecDeque<String>,
}

impl FileHashReader {
    pub fn new(root: &str) -> Self {
        Self {
            root: resolve_path(root),
            hashes: IndexMap::new(),
            order: VecDeque::new(),
        }
    }

    pub fn read_with(
        &mut self,
        rel_path: &str,
        file_system: &dyn ScanFileSystem,
    ) -> CoreResult<String> {
        if let Some(existing) = self.hashes.get(rel_path).cloned() {
            if let Some(position) = self.order.iter().position(|key| key == rel_path) {
                self.order.remove(position);
            }
            self.order.push_back(rel_path.to_owned());
            return Ok(existing);
        }
        let pending = (|| -> CoreResult<String> {
            let absolute = join_path(&self.root, rel_path);
            let bytes = file_system
                .read_bytes(&absolute)
                .map_err(|error| JsError::error(error.to_string()))?;
            let mut hasher = Sha256::new();
            hasher.update(&bytes);
            Ok(hasher
                .finalize()
                .iter()
                .map(|byte| format!("{byte:02x}"))
                .collect())
        })()
        .unwrap_or_default();
        self.hashes.insert(rel_path.to_owned(), pending.clone());
        self.order.push_back(rel_path.to_owned());
        while self.hashes.len() > 4096 {
            if let Some(oldest) = self.order.pop_front() {
                self.hashes.shift_remove(&oldest);
            } else {
                break;
            }
        }
        Ok(pending)
    }
}
