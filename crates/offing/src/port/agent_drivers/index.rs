//! Port of `src/agent-drivers/index.ts`.

use crate::port::agent_drivers::contract::AgentDriver;
use crate::port::agent_drivers::vendors::{
    VendorDriver, VendorRuntime, installed_drivers, installed_drivers_with,
};
use crate::port::required::CoreResult;

/// ```typescript
/// vendorByName(name: string)
/// ```
pub fn vendor_by_name(name: &str) -> Option<VendorDriver> {
    installed_drivers()
        .into_iter()
        .find(|driver| driver.name() == name)
}

pub fn vendor_by_name_with(name: &str, runtime: VendorRuntime) -> Option<VendorDriver> {
    installed_drivers_with(runtime)
        .into_iter()
        .find(|driver| driver.name() == name)
}

/// ```typescript
/// listDrivers(): Promise<string[]>
/// ```
pub fn list_drivers() -> CoreResult<Vec<String>> {
    list_drivers_with(&installed_drivers())
}

pub fn list_drivers_with(drivers: &[VendorDriver]) -> CoreResult<Vec<String>> {
    let mut lines = vec!["command\tuser supplied".to_owned(), "replay\t1".to_owned()];
    for driver in drivers {
        use crate::port::agent_drivers::contract::AgentDriver;
        let version = driver.version()?;
        lines.push(format!(
            "{}\t{}",
            driver.name(),
            version.as_deref().unwrap_or("not installed")
        ));
    }
    Ok(lines)
}
