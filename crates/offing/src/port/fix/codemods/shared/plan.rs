//! Port of `src/fix/codemods/shared/plan.ts`.

use indexmap::IndexMap;
use serde_json::Value;

use crate::port::collation::locale_compare;
use crate::port::required::CoreResult;
use crate::types::{FilePatch, Finding, SourceUsage};

/// A target that names one usage and the finding a refusal is reported against.
pub trait PlanTarget {
    fn usage(&self) -> &SourceUsage;
    fn finding(&self) -> &Finding;
}

/// Groups targets by the file their usage names, in scan order.
pub fn group_by_path<T: PlanTarget + Clone>(targets: &[T]) -> IndexMap<String, Vec<T>> {
    let mut by_path: IndexMap<String, Vec<T>> = IndexMap::new();
    for target in targets {
        by_path
            .entry(target.usage().location.path.clone())
            .or_default()
            .push(target.clone());
    }
    by_path
}

/// Sorts targets by usage position, then rule id, without mutating the caller's list.
pub fn sort_targets<T: PlanTarget + Clone>(
    targets: &[T],
    rule_id: impl Fn(&T) -> String,
) -> Vec<T> {
    let mut sorted = targets.to_vec();
    sorted.sort_by(|left, right| {
        let left_usage = left.usage();
        let right_usage = right.usage();
        let left_line = left_usage.location.line.unwrap_or(0.0);
        let right_line = right_usage.location.line.unwrap_or(0.0);
        left_line
            .partial_cmp(&right_line)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| {
                let left_column = left_usage.location.column.unwrap_or(0.0);
                let right_column = right_usage.location.column.unwrap_or(0.0);
                left_column
                    .partial_cmp(&right_column)
                    .unwrap_or(std::cmp::Ordering::Equal)
            })
            .then_with(|| locale_compare(&rule_id(left), &rule_id(right)))
    });
    sorted
}

/// Reports the same refusal for every target in a file.
pub fn decline_all<T: PlanTarget>(
    targets: &[T],
    refuse: &mut dyn FnMut(&Finding, &str),
    reason: &str,
) {
    for target in targets {
        refuse(target.finding(), reason);
    }
}

/// Plans every file in path order, keeping the patches of the files that change.
pub fn plan_each_file<T, F>(
    groups: &IndexMap<String, Vec<T>>,
    mut plan: F,
) -> CoreResult<Vec<FilePatch>>
where
    F: FnMut(&str, &[T]) -> CoreResult<Option<FilePatch>>,
{
    let mut paths: Vec<&String> = groups.keys().collect();
    paths.sort_by(|left, right| locale_compare(left, right));
    let mut patches = Vec::new();
    for path in paths {
        let targets = groups.get(path).map(Vec::as_slice).unwrap_or(&[]);
        if let Some(patch) = plan(path, targets)? {
            patches.push(patch);
        }
    }
    Ok(patches)
}

/// A JSON refusal callback adapter for recordings and integration seams.
pub fn no_refuse(_finding: &Finding, _reason: &str) {}
pub type Refuse<'a> = &'a mut dyn FnMut(&Finding, &str);
pub type JsonRefuse<'a> = &'a mut dyn FnMut(&Value, &str);
