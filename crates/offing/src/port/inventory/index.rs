//! Scaffold for `src/inventory/index.ts`.

const SOURCE: &str = "src/inventory/index.ts";

/// ```typescript
/// parseExport(text: string): unknown
/// ```
pub fn parse_export(_text_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "parseExport")
}

/// ```typescript
/// rulesFor(registries: readonly string[]): Promise<RegistryV2Rule[]>
/// ```
pub fn rules_for(_registries_1: &[String]) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "rulesFor")
}

/// ```typescript
/// runInventory(files: readonly string[], importers: readonly InventoryImporter[] = inventoryImporters, only?: string): Promise<InventoryReport>
/// ```
pub fn run_inventory(
    _files_1: &[String],
    _importers_2: Option<&[serde_json::Value]>,
    _only_3: Option<&str>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "runInventory")
}

/// ```typescript
/// callback_62_7(candidate)
/// ```
pub fn run_inventory_callback_62_7(
    _candidate_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_62_7")
}

/// ```typescript
/// callback_79_16(a, b)
/// ```
pub fn run_inventory_callback_79_16(
    _a_1: &serde_json::Value,
    _b_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_79_16")
}
