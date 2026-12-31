//! Shared contracts from the Offing 0.1.9 domain and detector SDK.

use serde::{Deserialize, Serialize};

pub use velella_ebb::types::domain::{
    DataInfo, EvidenceSource, MigrationGuidance, ReplacementRequirements, Severity, SourceLanguage,
    UsageMatcher,
};
pub use velella_ebb::types::registry::{Registry, RegistryRule};
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum Confidence {
    #[serde(rename = "exact")]
    Exact,
    #[serde(rename = "range")]
    Range,
    #[serde(rename = "inferred-from-lock")]
    InferredFromLock,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum IncompatibilityDomain {
    #[serde(rename = "javascript")]
    Javascript,
    #[serde(rename = "python")]
    Python,
    #[serde(rename = "database-driver")]
    DatabaseDriver,
    #[serde(rename = "build-tool")]
    BuildTool,
    #[serde(rename = "bioconductor")]
    Bioconductor,
    #[serde(rename = "kubernetes")]
    Kubernetes,
    #[serde(rename = "gpu")]
    Gpu,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum PredictionConfidence {
    #[serde(rename = "low")]
    Low,
    #[serde(rename = "medium")]
    Medium,
    #[serde(rename = "high")]
    High,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SourceLocation {
    pub path: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub column: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub json_pointer: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SourceUsageContract {
    pub id: String,
    pub matchers: Vec<UsageMatcher>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum SourceUsageKind {
    #[serde(rename = "import")]
    Import,
    #[serde(rename = "call")]
    Call,
    #[serde(rename = "config-key")]
    ConfigKey,
    #[serde(rename = "symbol")]
    Symbol,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SourceUsage {
    pub kind: SourceUsageKind,
    pub language: SourceLanguage,
    pub symbol: String,
    pub location: SourceLocation,
    pub excerpt: String,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum MigrationImpactLevel {
    #[serde(rename = "none")]
    None,
    #[serde(rename = "low")]
    Low,
    #[serde(rename = "medium")]
    Medium,
    #[serde(rename = "high")]
    High,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MigrationImpact {
    pub usage_count: f64,
    pub affected_files: f64,
    pub level: MigrationImpactLevel,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SourceUsageAnalysis {
    pub contract_id: String,
    pub usages: Vec<SourceUsage>,
    pub impact: MigrationImpact,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeprecationRule {
    pub id: String,
    pub ecosystem: String,
    pub title: String,
    pub summary: String,
    pub severity: Severity,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub replacement: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub requires: Option<ReplacementRequirements>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deadline: Option<String>,
    pub sources: Vec<EvidenceSource>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub migration: Option<MigrationGuidance>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum EffortReasonFactor {
    #[serde(rename = "affected-files")]
    AffectedFiles,
    #[serde(rename = "breaking-apis")]
    BreakingApis,
    #[serde(rename = "codemod")]
    Codemod,
    #[serde(rename = "receipts")]
    Receipts,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EffortReason {
    pub factor: EffortReasonFactor,
    pub detail: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Effort {
    pub low_hours: f64,
    pub likely_hours: f64,
    pub high_hours: f64,
    pub affected_files: f64,
    pub reasons: Vec<EffortReason>,
    pub method_url: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StatedVersion {
    pub purl: String,
    pub version: String,
    pub location: SourceLocation,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IncompatibilitySource {
    pub url: String,
    pub title: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Incompatibility {
    pub domain: IncompatibilityDomain,
    pub subject: StatedVersion,
    pub requires: StatedVersion,
    pub constraint: String,
    pub source: IncompatibilitySource,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FindingSupport {
    pub provider: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub plan: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Finding {
    pub id: String,
    pub rule_id: String,
    pub detector: String,
    pub title: String,
    pub summary: String,
    pub severity: Severity,
    pub confidence: Confidence,
    pub location: SourceLocation,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dependency_path: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub replacement: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub requires: Option<ReplacementRequirements>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deadline: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub support: Option<FindingSupport>,
    pub sources: Vec<EvidenceSource>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub advisory_ids: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub usages: Option<Vec<SourceUsage>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub impact: Option<MigrationImpact>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub migration: Option<MigrationGuidance>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub effort: Option<Effort>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub packages: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub affected_packages: Option<f64>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanSelection {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub only: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exclude: Option<Vec<String>>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UnclassifiedReference {
    pub detector: String,
    pub component: String,
    pub reference: String,
    pub reason: String,
    pub location: SourceLocation,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UnclassifiedSummary {
    pub count: f64,
    pub references: Vec<UnclassifiedReference>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SuppressionRef {
    pub rule_id: String,
    pub path: String,
    pub expires: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub owner: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub days_left: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub days_ago: Option<f64>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SuppressionState {
    pub suppressed: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub today: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub warn_within_days: Option<f64>,
    pub expiring: Vec<SuppressionRef>,
    pub expired: Vec<SuppressionRef>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanCoverage {
    pub ecosystems: Vec<String>,
    pub files_read: Vec<String>,
    pub unsupported_files: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub truncated: Option<bool>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanIdentity {
    pub commit: Option<String>,
    pub offing_version: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PolicyScope {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ecosystem: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PolicyRule {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ecosystem: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    pub id: String,
    #[serde(rename = "days-left", skip_serializing_if = "Option::is_none")]
    pub days_left: Option<f64>,
    #[serde(rename = "after-eol", skip_serializing_if = "Option::is_none")]
    pub after_eol: Option<bool>,
    #[serde(
        rename = "minimum-prediction-confidence",
        skip_serializing_if = "Option::is_none"
    )]
    pub minimum_prediction_confidence: Option<PredictionConfidence>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub severity: Option<Severity>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PolicyException {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ecosystem: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub owner: Option<String>,
    pub reason: String,
    pub expires: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LifecyclePolicy {
    pub rules: Vec<PolicyRule>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exceptions: Option<Vec<PolicyException>>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PolicyViolationPredicted {
    pub date: String,
    pub confidence: PredictionConfidence,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PolicyViolationExpiredException {
    pub reason: String,
    pub expires: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PolicyViolation {
    pub rule: String,
    pub finding_id: String,
    pub path: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub predicted: Option<PolicyViolationPredicted>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expired_exception: Option<PolicyViolationExpiredException>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum ImageComponentKind {
    #[serde(rename = "os")]
    Os,
    #[serde(rename = "runtime")]
    Runtime,
    #[serde(rename = "package")]
    Package,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum ImageComponentStatus {
    #[serde(rename = "affected")]
    Affected,
    #[serde(rename = "not-affected")]
    NotAffected,
    #[serde(rename = "no-data")]
    NoData,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImageComponent {
    pub kind: ImageComponentKind,
    pub purl: String,
    pub version: String,
    pub location: SourceLocation,
    pub status: ImageComponentStatus,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum JobDeadlineState {
    #[serde(rename = "broken")]
    Broken,
    #[serde(rename = "dated")]
    Dated,
    #[serde(rename = "undated")]
    Undated,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JobDeadlineCause {
    pub finding_id: String,
    pub rule_id: String,
    pub line: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub matrix: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JobDeadline {
    pub path: String,
    pub job: String,
    pub line: f64,
    pub state: JobDeadlineState,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date: Option<String>,
    pub reason: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cause: Option<JobDeadlineCause>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum ScanResultSchemaVersion {
    #[serde(rename = "offing.scan.v1")]
    OffingScanV1,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanResultImage {
    pub target: String,
    pub components: Vec<ImageComponent>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanResultPolicy {
    pub violations: Vec<PolicyViolation>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanResult {
    pub schema_version: ScanResultSchemaVersion,
    pub root: String,
    pub scanned_at: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub identity: Option<ScanIdentity>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image: Option<ScanResultImage>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub policy: Option<ScanResultPolicy>,
    pub findings: Vec<Finding>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub jobs: Option<Vec<JobDeadline>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unclassified: Option<UnclassifiedSummary>,
    pub diagnostics: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub selection: Option<ScanSelection>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<DataInfo>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub suppressions: Option<SuppressionState>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub as_of: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub coverage: Option<ScanCoverage>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub incompatibilities: Option<Vec<Incompatibility>>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RiskInputs {
    pub days_past_end_of_life: f64,
    pub usage_count: f64,
    pub advisories: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RiskScorePoints {
    pub end_of_life: f64,
    pub usage: f64,
    pub advisories: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RiskScore {
    pub score: f64,
    pub inputs: RiskInputs,
    pub points: RiskScorePoints,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ActionableMessage {
    pub cause: String,
    pub next_step: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlanItem {
    pub id: String,
    pub finding_id: String,
    pub title: String,
    pub severity: Severity,
    pub touches: Vec<String>,
    pub branch: String,
    pub wave: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub effort: Option<Effort>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Wave {
    pub index: f64,
    pub item_ids: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlanSummary {
    pub items: f64,
    pub waves: f64,
    pub by_severity: std::collections::BTreeMap<String, u64>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlanUpgrade {
    pub runtime: String,
    pub current: String,
    pub file: String,
    pub deadline: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub supported_until: Option<String>,
    pub path: Vec<String>,
    pub complete: bool,
    pub reason: String,
    pub evidence: Vec<String>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum PlanSchema {
    #[serde(rename = "offing.plan.v1")]
    OffingPlanV1,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Plan {
    pub schema: PlanSchema,
    pub waves: Vec<Wave>,
    pub items: Vec<PlanItem>,
    pub summary: PlanSummary,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub upgrades: Option<Vec<PlanUpgrade>>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FilePatch {
    pub path: String,
    pub diff: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub warnings: Option<Vec<String>>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FixRefusal {
    pub fixer: String,
    pub finding_id: String,
    pub rule_id: String,
    pub path: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line: Option<f64>,
    pub reason: String,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum MultiScanResultSchemaVersion {
    #[serde(rename = "offing.multi-scan.v1")]
    OffingMultiScanV1,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MultiScanResultProjects {
    pub path: String,
    pub findings: f64,
    pub result: ScanResult,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MultiScanResultTotal {
    pub projects: f64,
    pub findings: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MultiScanResult {
    pub schema_version: MultiScanResultSchemaVersion,
    pub projects: Vec<MultiScanResultProjects>,
    pub total: MultiScanResultTotal,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DetectorContext {
    pub root: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scanned_at: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DetectorAnalysis {
    pub findings: Vec<DetectorFinding>,
    pub unclassified: Vec<DetectorUnclassifiedReference>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DetectorInputs {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file_names: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub extensions: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub directories: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_extensions: Option<Vec<String>>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DetectorLimits {
    pub maximum_file_bytes: f64,
    pub maximum_directory_depth: f64,
    pub vendored_directories: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DetectorFindingSupport {
    pub provider: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub plan: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DetectorFinding {
    pub id: String,
    pub rule_id: String,
    pub title: String,
    pub summary: String,
    pub severity: Severity,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub confidence: Option<Confidence>,
    pub location: SourceLocation,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dependency_path: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub replacement: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub requires: Option<ReplacementRequirements>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deadline: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub support: Option<DetectorFindingSupport>,
    pub sources: Vec<EvidenceSource>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub advisory_ids: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub usages: Option<Vec<SourceUsage>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub impact: Option<MigrationImpact>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub migration: Option<MigrationGuidance>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub effort: Option<Effort>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub packages: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub affected_packages: Option<f64>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DetectorUnclassifiedReference {
    pub component: String,
    pub reference: String,
    pub reason: String,
    pub location: SourceLocation,
}

/// Shared detector boundary from `src/sdk.ts`. Ports implement the required scan.
pub trait Detector {
    fn id(&self) -> &str;
    fn api_version(&self) -> &str;
    fn inputs(&self) -> Option<&DetectorInputs>;
    fn scan(&self, context: &DetectorContext) -> crate::StubResult<Vec<DetectorFinding>>;
}

/// The host filesystem boundary from `src/file-system.ts`.
pub trait ScanFileSystem {
    fn read_directory(&self, path: &str) -> std::io::Result<Vec<DirectoryEntry>>;
    fn read_bytes(&self, path: &str) -> std::io::Result<Vec<u8>>;
    fn read_text(&self, path: &str) -> std::io::Result<String>;
    fn size(&self, path: &str) -> std::io::Result<u64>;
    fn stat(&self, path: &str) -> std::io::Result<FileStat>;
    fn exists(&self, path: &str) -> std::io::Result<bool>;
    fn real_path(&self, path: &str) -> std::io::Result<String>;
    fn write_text(&self, path: &str, content: &str) -> std::io::Result<()>;
    fn write_text_atomically(&self, path: &str, content: &str) -> std::io::Result<()>;
    fn copy(&self, from: &str, to: &str) -> std::io::Result<()>;
    fn make_temporary_directory(&self, prefix: &str) -> std::io::Result<String>;
    fn remove(&self, path: &str) -> std::io::Result<()>;
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DirectoryEntry {
    pub name: String,
    pub is_directory: bool,
    pub is_file: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FileStat {
    pub size: u64,
    pub mtime_ms: f64,
}
