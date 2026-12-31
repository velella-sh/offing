//! Scaffold for `src/plan-render.ts`.

const SOURCE: &str = "src/plan-render.ts";

/// ```typescript
/// emptyPlanMessage(): string
/// ```
pub fn empty_plan_message() -> crate::StubResult<String> {
    crate::stub(SOURCE, "emptyPlanMessage")
}

/// ```typescript
/// renderItem(item: PlanItem): string[]
/// ```
pub fn render_item(_item_1: &crate::types::PlanItem) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "renderItem")
}

/// ```typescript
/// callback_10_61(line)
/// ```
pub fn render_item_callback_10_61(
    _line_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_10_61")
}

/// ```typescript
/// renderUpgrade(upgrade: PlanUpgrade): string[]
/// ```
pub fn render_upgrade(_upgrade_1: &crate::types::PlanUpgrade) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "renderUpgrade")
}

/// ```typescript
/// callback_26_29(url)
/// ```
pub fn render_upgrade_callback_26_29(
    _url_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_26_29")
}

/// ```typescript
/// planHeading(tasks: number, waves: number): string
/// ```
pub fn plan_heading(_tasks_1: f64, _waves_2: f64) -> crate::StubResult<String> {
    crate::stub(SOURCE, "planHeading")
}

/// ```typescript
/// renderPlanText(plan: Plan, wave?: number): string
/// ```
pub fn render_plan_text(
    _plan_1: &crate::types::Plan,
    _wave_2: Option<f64>,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "renderPlanText")
}

/// ```typescript
/// callback_45_69(entry)
/// ```
pub fn render_plan_text_callback_45_69(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_45_69")
}

/// ```typescript
/// callback_46_39(item)
/// ```
pub fn render_plan_text_callback_46_39(
    _item_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_46_39")
}

/// ```typescript
/// callback_50_37(id)
/// ```
pub fn render_plan_text_callback_50_37(
    _id_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_50_37")
}

/// ```typescript
/// callback_50_66(item): item is PlanItem
/// ```
pub fn render_plan_text_callback_50_66(_item_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "callback_50_66")
}
