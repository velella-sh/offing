//! Port of `src/detectors/terraform/parse-lock.ts`.

use regex::Regex;
use serde::{Deserialize, Serialize};
use std::sync::LazyLock;

use crate::port::detectors::terraform::hcl::{
    MAXIMUM_DECLARATIONS, direct_blocks, prepare_hcl, string_attributes,
};

pub use crate::port::detectors::terraform::hcl::MAXIMUM_INPUT_BYTES;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TerraformLockedProvider {
    pub address: String,
    pub value: String,
    pub line: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub constraints: Option<String>,
}

static LABEL: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"^\s*"([^"\\$%{}\s]+)"\s*$"#).expect("provider label regex"));
static ADDRESS: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^[A-Za-z0-9.-]+(?:/[A-Za-z0-9._-]+){2}$").expect("provider address regex")
});

/// Parse the locked provider versions from a `.terraform.lock.hcl` file.
pub fn parse_terraform_lock(contents: &str) -> Vec<TerraformLockedProvider> {
    let Some(hcl) = prepare_hcl(contents) else {
        return Vec::new();
    };
    let mut providers = Vec::new();
    for block in direct_blocks(&hcl, 0, hcl.source.len()) {
        if block.name != "provider" {
            continue;
        }
        let Some(address) = LABEL
            .captures(&block.header)
            .and_then(|captures| captures.get(1))
            .map(|group| group.as_str().to_owned())
        else {
            continue;
        };
        if !ADDRESS.is_match(&address) {
            continue;
        }
        let attributes = string_attributes(&hcl, block.body_start, block.body_end);
        let Some(version) = attributes
            .iter()
            .find(|attribute| attribute.name == "version")
        else {
            continue;
        };
        let constraints = attributes
            .iter()
            .find(|attribute| attribute.name == "constraints")
            .map(|attribute| attribute.value.clone());
        providers.push(TerraformLockedProvider {
            address,
            value: version.value.clone(),
            line: version.line,
            constraints,
        });
        if providers.len() >= MAXIMUM_DECLARATIONS {
            break;
        }
    }
    providers
}
