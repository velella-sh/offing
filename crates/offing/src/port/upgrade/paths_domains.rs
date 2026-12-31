//! Scaffold for `src/upgrade/paths-domains.ts`.

const SOURCE: &str = "src/upgrade/paths-domains.ts";

/// ```typescript
/// identityOf(purl: string): string
/// ```
pub fn identity_of(_purl_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "identityOf")
}

/// ```typescript
/// byIdentity(record: Readonly<Record<string, string>>, label: string): Map<string, string>
/// ```
pub fn by_identity(
    _record_1: &serde_json::Value,
    _label_2: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "byIdentity")
}

/// ```typescript
/// knownPurls(components: readonly UpgradePathComponent[], start: ReadonlyMap<string, string>, target: ReadonlyMap<string, string>): Set<string>
/// ```
pub fn known_purls(
    _components_1: &[serde_json::Value],
    _start_2: &serde_json::Value,
    _target_3: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "knownPurls")
}

/// ```typescript
/// callback_40_32(component)
/// ```
pub fn known_purls_callback_40_32(
    _component_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_40_32")
}

/// ```typescript
/// relevantTables(tables: readonly CompatibilityTable[], known: ReadonlySet<string>)
/// ```
pub fn relevant_tables(
    _tables_1: &[serde_json::Value],
    _known_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "relevantTables")
}

/// ```typescript
/// callback_52_31(table)
/// ```
pub fn relevant_tables_callback_52_31(
    _table_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_52_31")
}

/// ```typescript
/// callback_54_29(row)
/// ```
pub fn relevant_tables_callback_52_31_callback_54_29(
    _row_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_54_29")
}

/// ```typescript
/// domainOf(component: UpgradePathComponent, start: ReadonlyMap<string, string>, target: ReadonlyMap<string, string>, row: CompatibilityRow | undefined): Domain
/// ```
pub fn domain_of(
    _component_1: &serde_json::Value,
    _start_2: &serde_json::Value,
    _target_3: &serde_json::Value,
    _row_4: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "domainOf")
}

/// ```typescript
/// compare(left: string, right: string)
/// ```
pub fn domain_of_compare(_left_1: &str, _right_2: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "compare")
}

/// ```typescript
/// buildDomains(components: readonly UpgradePathComponent[], start: ReadonlyMap<string, string>, target: ReadonlyMap<string, string>, supplied: readonly CompatibilityTable[] | undefined): { domains: Domain[]; tables: CompatibilityTable[] }
/// ```
pub fn build_domains(
    _components_1: &[serde_json::Value],
    _start_2: &serde_json::Value,
    _target_3: &serde_json::Value,
    _supplied_4: Option<&[serde_json::Value]>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "buildDomains")
}

/// ```typescript
/// callback_93_61([row, subject])
/// ```
pub fn build_domains_callback_93_61(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_93_61")
}

/// ```typescript
/// callback_95_10(component)
/// ```
pub fn build_domains_callback_95_10(
    _component_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_95_10")
}

/// ```typescript
/// callback_96_11(left, right)
/// ```
pub fn build_domains_callback_96_11(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_96_11")
}
