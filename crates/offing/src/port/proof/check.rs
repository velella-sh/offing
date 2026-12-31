//! Scaffold for `src/proof/check.ts`.

const SOURCE: &str = "src/proof/check.ts";

/// ```typescript
/// readRegular(path: string, limit: number): Promise<Buffer>
/// ```
pub fn read_regular(_path_1: &str, _limit_2: f64) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "readRegular")
}

/// ```typescript
/// readProof(file: string): Promise<Proof>
/// ```
pub fn read_proof(_file_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "readProof")
}

/// ```typescript
/// callback_51_11(bytes)
/// ```
pub fn read_proof_callback_51_11(
    _bytes_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_51_11")
}

/// ```typescript
/// callback_52_12()
/// ```
pub fn read_proof_callback_52_12() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_52_12")
}

/// ```typescript
/// git(repo: string, args: string[]): Promise<string>
/// ```
pub fn git(_repo_1: &str, _args_2: &[String]) -> crate::StubResult<String> {
    crate::stub(SOURCE, "git")
}

/// ```typescript
/// checkCommit(repo: string, label: "base" | "head", commit: string): Promise<void>
/// ```
pub fn check_commit(_repo_1: &str, _label_2: &str, _commit_3: &str) -> crate::StubResult<()> {
    crate::stub(SOURCE, "checkCommit")
}

/// ```typescript
/// callback_78_109()
/// ```
pub fn check_commit_callback_78_109() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_78_109")
}

/// ```typescript
/// countPaths(output: string): Proof["diff"]
/// ```
pub fn count_paths(_output_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "countPaths")
}

/// ```typescript
/// readProofRange(repo: string, range: Proof["range"]): Promise<Proof["diff"]>
/// ```
pub fn read_proof_range(
    _repo_1: &str,
    _range_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "readProofRange")
}

/// ```typescript
/// callback_107_82()
/// ```
pub fn read_proof_range_callback_107_82() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_107_82")
}

/// ```typescript
/// callback_125_12()
/// ```
pub fn read_proof_range_callback_125_12() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_125_12")
}

/// ```typescript
/// checkDiff(repo: string, { range, diff }: Proof): Promise<void>
/// ```
pub fn check_diff(_repo_1: &str, _binding_2: &serde_json::Value) -> crate::StubResult<()> {
    crate::stub(SOURCE, "checkDiff")
}

/// ```typescript
/// checkLogs(folder: string, proof: Proof): Promise<void>
/// ```
pub fn check_logs(_folder_1: &str, _proof_2: &serde_json::Value) -> crate::StubResult<()> {
    crate::stub(SOURCE, "checkLogs")
}

/// ```typescript
/// callback_142_89()
/// ```
pub fn check_logs_callback_142_89() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_142_89")
}

/// ```typescript
/// verifyProof(file: string, repo: string): Promise<void>
/// ```
pub fn verify_proof(_file_1: &str, _repo_2: &str) -> crate::StubResult<()> {
    crate::stub(SOURCE, "verifyProof")
}
