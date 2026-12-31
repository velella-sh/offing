//! Scaffold for `src/actions-rescue.ts`.

const SOURCE: &str = "src/actions-rescue.ts";

/// ```typescript
/// git(root: string, ...args: string[]): Promise<string>
/// ```
pub fn git(_root_1: &str, _args_2: &[String]) -> crate::StubResult<String> {
    crate::stub(SOURCE, "git")
}

/// ```typescript
/// originRepository(url: string, origin = "https://github.com"): string | undefined
/// ```
pub fn origin_repository(
    _url_1: &str,
    _origin_2: Option<&serde_json::Value>,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "originRepository")
}

/// ```typescript
/// assertPublishable(root: string, baseBranch: string, branch = RESCUE_BRANCH): Promise<void>
/// ```
pub fn assert_publishable(
    _root_1: &str,
    _base_branch_2: &str,
    _branch_3: Option<&serde_json::Value>,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "assertPublishable")
}

/// ```typescript
/// callback_70_32(email)
/// ```
pub fn assert_publishable_callback_70_32(
    _email_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_70_32")
}

/// ```typescript
/// plan(result, source)
/// ```
pub fn plan(
    _result_1: &serde_json::Value,
    _source_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "plan")
}

/// ```typescript
/// rescueCheckout(root: string, repository: string, access: RescueAccess, publication: CheckoutPublication = RESCUE): Promise<RescueOutcome>
/// ```
pub fn rescue_checkout(
    _root_1: &str,
    _repository_2: &str,
    _access_3: &serde_json::Value,
    _publication_4: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "rescueCheckout")
}

/// ```typescript
/// authenticate(origin: string, token: string): () => void
/// ```
pub fn authenticate(_origin_1: &str, _token_2: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "authenticate")
}

/// ```typescript
/// callback_129_10()
/// ```
pub fn authenticate_callback_129_10() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_129_10")
}

/// ```typescript
/// rescueClone(repository: string, access: RescueAccess): Promise<RescueOutcome>
/// ```
pub fn rescue_clone(
    _repository_1: &str,
    _access_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "rescueClone")
}

/// ```typescript
/// rescueOrganization(namespace: string, access: RescueAccess, selection: RescueSelection = {}): Promise<OrganizationRescue>
/// ```
pub fn rescue_organization(
    _namespace_1: &str,
    _access_2: &serde_json::Value,
    _selection_3: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "rescueOrganization")
}

/// ```typescript
/// callback_168_13(repo)
/// ```
pub fn rescue_organization_callback_168_13(
    _repo_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_168_13")
}

/// ```typescript
/// callback_169_13(repo)
/// ```
pub fn rescue_organization_callback_169_13(
    _repo_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_169_13")
}

/// ```typescript
/// callback_170_13(repo)
/// ```
pub fn rescue_organization_callback_170_13(
    _repo_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_170_13")
}

/// ```typescript
/// callback_171_13(repo)
/// ```
pub fn rescue_organization_callback_171_13(
    _repo_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_171_13")
}

/// ```typescript
/// callback_172_13(repo)
/// ```
pub fn rescue_organization_callback_172_13(
    _repo_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_172_13")
}

/// ```typescript
/// callback_173_10(repo)
/// ```
pub fn rescue_organization_callback_173_10(
    _repo_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_173_10")
}

/// ```typescript
/// callback_174_11(a, b)
/// ```
pub fn rescue_organization_callback_174_11(
    _a_1: &serde_json::Value,
    _b_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_174_11")
}

/// ```typescript
/// describeRescue({ repository, status, number, url, fixes, refusals }: RescueOutcome): string
/// ```
pub fn describe_rescue(_binding_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "describeRescue")
}

/// ```typescript
/// callback_197_21({ path, line, reason })
/// ```
pub fn describe_rescue_callback_197_21(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_197_21")
}
