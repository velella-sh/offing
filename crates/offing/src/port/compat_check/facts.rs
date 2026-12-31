//! Scaffold for `src/compat-check/facts.ts`.

const SOURCE: &str = "src/compat-check/facts.ts";

/// ```typescript
/// openRepository(root: string, ignored: (path: string) => boolean): Promise<Repository>
/// ```
pub fn open_repository(
    _root_1: &str,
    _ignored_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "openRepository")
}

/// ```typescript
/// callback_54_74(path)
/// ```
pub fn open_repository_callback_54_74(
    _path_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_54_74")
}

/// ```typescript
/// read(wanted)
/// ```
pub fn open_repository_read(_wanted_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "read")
}

/// ```typescript
/// callback_60_39(candidate)
/// ```
pub fn open_repository_read_callback_60_39(
    _candidate_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_60_39")
}

/// ```typescript
/// callback_61_76()
/// ```
pub fn open_repository_read_callback_61_76() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_61_76")
}

/// ```typescript
/// tablePurls(): ReadonlySet<string>
/// ```
pub fn table_purls() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "tablePurls")
}

/// ```typescript
/// callback_71_53(table)
/// ```
pub fn table_purls_callback_71_53(
    _table_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_71_53")
}

/// ```typescript
/// callback_72_31(row)
/// ```
pub fn table_purls_callback_72_31(
    _row_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_72_31")
}

/// ```typescript
/// callback_72_74(requirement)
/// ```
pub fn table_purls_callback_72_31_callback_72_74(
    _requirement_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_72_74")
}

/// ```typescript
/// lineOf(contents: string, needle: string): number
/// ```
pub fn line_of(_contents_1: &str, _needle_2: &str) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "lineOf")
}

/// ```typescript
/// fact(file: RepositoryFile, purl: string, version: string, line: number, extra: { line?: boolean; build?: string; workspace?: string } = {}): VersionFact
/// ```
pub fn fact(
    _file_1: &serde_json::Value,
    _purl_2: &str,
    _version_3: &str,
    _line_4: f64,
    _extra_5: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "fact")
}

/// ```typescript
/// json(contents: string): Record<string, unknown>
/// ```
pub fn json(_contents_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "json")
}

/// ```typescript
/// record(value: unknown): Record<string, unknown>
/// ```
pub fn record(_value_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "record")
}

/// ```typescript
/// lockedVersion(root: string, workspace: string, name: string, load: (directory: string) => Promise<ResolvedVersions>): Promise<string | undefined>
/// ```
pub fn locked_version(
    _root_1: &str,
    _workspace_2: &str,
    _name_3: &str,
    _load_4: &serde_json::Value,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "lockedVersion")
}

/// ```typescript
/// cached<T>(load: (directory: string) => Promise<T>): (directory: string) => Promise<T>
/// ```
pub fn cached(_load_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "cached")
}

/// ```typescript
/// callback_125_10(directory)
/// ```
pub fn cached_callback_125_10(
    _directory_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_125_10")
}

/// ```typescript
/// npmFacts(repository: Repository, known: ReadonlySet<string>): Promise<VersionFact[]>
/// ```
pub fn npm_facts(
    _repository_1: &serde_json::Value,
    _known_2: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "npmFacts")
}

/// ```typescript
/// callback_135_24(directory)
/// ```
pub fn npm_facts_callback_135_24(
    _directory_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_135_24")
}

/// ```typescript
/// callback_137_44(name)
/// ```
pub fn npm_facts_callback_137_44(
    _name_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_137_44")
}

/// ```typescript
/// pythonDependencies(file: RepositoryFile): { name: string; constraint: string; line: number }[]
/// ```
pub fn python_dependencies(
    _file_1: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "pythonDependencies")
}

/// ```typescript
/// callback_160_47(text, index)
/// ```
pub fn python_dependencies_callback_160_47(
    _text_1: &serde_json::Value,
    _index_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_160_47")
}

/// ```typescript
/// pythonFacts(repository: Repository, known: ReadonlySet<string>): Promise<VersionFact[]>
/// ```
pub fn python_facts(
    _repository_1: &serde_json::Value,
    _known_2: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "pythonFacts")
}

/// ```typescript
/// callback_169_24(directory)
/// ```
pub fn python_facts_callback_169_24(
    _directory_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_169_24")
}

/// ```typescript
/// callback_175_43(name)
/// ```
pub fn python_facts_callback_175_43(
    _name_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_175_43")
}

/// ```typescript
/// bioconductorFacts(repository: Repository, known: ReadonlySet<string>): Promise<VersionFact[]>
/// ```
pub fn bioconductor_facts(
    _repository_1: &serde_json::Value,
    _known_2: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "bioconductorFacts")
}

/// ```typescript
/// callback_195_44(name)
/// ```
pub fn bioconductor_facts_callback_195_44(
    _name_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_195_44")
}

/// ```typescript
/// add(purl: string, version: unknown, needle: string)
/// ```
pub fn bioconductor_facts_add(
    _purl_1: &str,
    _version_2: &serde_json::Value,
    _needle_3: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "add")
}

/// ```typescript
/// gradleBuildFacts(file: RepositoryFile): VersionFact[]
/// ```
pub fn gradle_build_facts(
    _file_1: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "gradleBuildFacts")
}

/// ```typescript
/// callback_216_55(declaration)
/// ```
pub fn gradle_build_facts_callback_216_55(
    _declaration_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_216_55")
}

/// ```typescript
/// callback_222_65({ kind, value, line })
/// ```
pub fn gradle_build_facts_callback_222_65(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_222_65")
}

/// ```typescript
/// buildFileFacts(file: RepositoryFile): VersionFact[]
/// ```
pub fn build_file_facts(_file_1: &serde_json::Value) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "buildFileFacts")
}

/// ```typescript
/// callback_231_44(declaration)
/// ```
pub fn build_file_facts_callback_231_44(
    _declaration_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_231_44")
}

/// ```typescript
/// callback_239_44({ value, line })
/// ```
pub fn build_file_facts_callback_239_44(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_239_44")
}

/// ```typescript
/// callback_245_60({ kind, value, line })
/// ```
pub fn build_file_facts_callback_245_60(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_245_60")
}

/// ```typescript
/// serverFacts(repository: Repository): Promise<VersionFact[]>
/// ```
pub fn server_facts(
    _repository_1: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "serverFacts")
}

/// ```typescript
/// callback_261_39(name)
/// ```
pub fn server_facts_callback_261_39(
    _name_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_261_39")
}

/// ```typescript
/// callback_262_24(file)
/// ```
pub fn server_facts_callback_262_24(
    _file_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_262_24")
}

/// ```typescript
/// callback_263_41(declaration)
/// ```
pub fn server_facts_callback_262_24_callback_263_41(
    _declaration_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_263_41")
}

/// ```typescript
/// runtimeFacts(root: string, ignored: (path: string) => boolean): Promise<VersionFact[]>
/// ```
pub fn runtime_facts(
    _root_1: &str,
    _ignored_2: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "runtimeFacts")
}

/// ```typescript
/// collectVersionFacts(repository: Repository, ignored: (path: string) => boolean): Promise<VersionFact[]>
/// ```
pub fn collect_version_facts(
    _repository_1: &serde_json::Value,
    _ignored_2: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "collectVersionFacts")
}

/// ```typescript
/// callback_304_41(name)
/// ```
pub fn collect_version_facts_callback_304_41(
    _name_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_304_41")
}

/// ```typescript
/// callback_309_22({ purl })
/// ```
pub fn collect_version_facts_callback_309_22(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_309_22")
}

/// ```typescript
/// callback_315_5(entry)
/// ```
pub fn collect_version_facts_callback_315_5(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_315_5")
}

/// ```typescript
/// versionsOf({ version, line }: VersionFact): string[]
/// ```
pub fn versions_of(_binding_1: &serde_json::Value) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "versionsOf")
}

/// ```typescript
/// callback_325_27(patch)
/// ```
pub fn versions_of_callback_325_27(
    _patch_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_325_27")
}

/// ```typescript
/// callback_325_81()
/// ```
pub fn versions_of_callback_325_27_callback_325_81() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_325_81")
}

/// ```typescript
/// nearest(subject: VersionFact, candidates: readonly VersionFact[]): VersionFact[]
/// ```
pub fn nearest(
    _subject_1: &serde_json::Value,
    _candidates_2: &[serde_json::Value],
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "nearest")
}

/// ```typescript
/// callback_334_37(candidate)
/// ```
pub fn nearest_callback_334_37(
    _candidate_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_334_37")
}

/// ```typescript
/// incompatibility(domain: IncompatibilityDomain, subject: VersionFact, requires: VersionFact, constraint: string, source: { url: string; title: string }): Incompatibility
/// ```
pub fn incompatibility(
    _domain_1: &crate::types::IncompatibilityDomain,
    _subject_2: &serde_json::Value,
    _requires_3: &serde_json::Value,
    _constraint_4: &str,
    _source_5: &serde_json::Value,
) -> crate::StubResult<crate::types::Incompatibility> {
    crate::stub(SOURCE, "incompatibility")
}

/// ```typescript
/// side({ purl, version, location }: VersionFact)
/// ```
pub fn incompatibility_side(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "side")
}
