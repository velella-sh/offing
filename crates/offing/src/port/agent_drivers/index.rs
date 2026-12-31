//! Scaffold for `src/agent-drivers/index.ts`.

const SOURCE: &str = "src/agent-drivers/index.ts";

/// ```typescript
/// vendorByName(name: string)
/// ```
pub fn vendor_by_name(_name_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "vendorByName")
}

/// ```typescript
/// callback_4_32(driver)
/// ```
pub fn vendor_by_name_callback_4_32(
    _driver_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_4_32")
}

/// ```typescript
/// listDrivers(): Promise<string[]>
/// ```
pub fn list_drivers() -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "listDrivers")
}

/// ```typescript
/// callback_9_26(driver)
/// ```
pub fn list_drivers_callback_9_26(
    _driver_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_9_26")
}
