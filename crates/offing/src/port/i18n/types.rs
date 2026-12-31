//! Port of `src/i18n/types.ts`.

use std::collections::BTreeMap;

pub type Translation = [String; 5];
pub type Entries = BTreeMap<String, Translation>;

pub fn parse_entries(json: &str) -> Entries {
    serde_json::from_str(json).expect("the baseline i18n catalog is valid JSON")
}
