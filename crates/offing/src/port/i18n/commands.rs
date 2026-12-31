//! Port of `src/i18n/commands.ts`.

use crate::port::i18n::types::{Entries, parse_entries};
use std::sync::OnceLock;

static ENTRIES: OnceLock<Entries> = OnceLock::new();

pub fn entries() -> &'static Entries {
    ENTRIES.get_or_init(|| parse_entries(include_str!("commands.json")))
}

pub const SOURCE: &str = "`src/i18n/commands.ts`";
