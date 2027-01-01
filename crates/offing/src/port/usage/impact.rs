//! Port of `src/usage/impact.ts`.

use std::collections::HashSet;

use crate::types::{MigrationImpact, MigrationImpactLevel, SourceUsage};

pub fn impact_for(usages: &[SourceUsage]) -> MigrationImpact {
    let usage_count = usages.len() as f64;
    let affected_files: HashSet<&str> = usages
        .iter()
        .map(|usage| usage.location.path.as_str())
        .collect();
    let level = if usage_count == 0.0 {
        MigrationImpactLevel::None
    } else if usage_count <= 3.0 {
        MigrationImpactLevel::Low
    } else if usage_count <= 10.0 {
        MigrationImpactLevel::Medium
    } else {
        MigrationImpactLevel::High
    };
    MigrationImpact {
        usage_count,
        affected_files: affected_files.len() as f64,
        level,
    }
}
