//! Scaffold for `src/badge.ts`.

const SOURCE: &str = "src/badge.ts";

/// ```typescript
/// badgeState(result: BadgeScan, expiredFailure = false): BadgeState
/// ```
pub fn badge_state(
    _result_1: &serde_json::Value,
    _expired_failure_2: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "badgeState")
}

/// ```typescript
/// callback_41_11(severity)
/// ```
pub fn badge_state_callback_41_11(
    _severity_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_41_11")
}

/// ```typescript
/// callback_41_46(finding)
/// ```
pub fn badge_state_callback_41_11_callback_41_46(
    _finding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_41_46")
}

/// ```typescript
/// renderBadgeEndpoint(result: Pick<ScanResult, "findings" | "data">, expiredFailure = false): string
/// ```
pub fn render_badge_endpoint(
    _result_1: &serde_json::Value,
    _expired_failure_2: Option<&serde_json::Value>,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "renderBadgeEndpoint")
}

/// ```typescript
/// layoutFor(style: BadgeStyle): BadgeLayout
/// ```
pub fn layout_for(_style_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "layoutFor")
}

/// ```typescript
/// luminance(hex: string): number
/// ```
pub fn luminance(_hex_1: &str) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "luminance")
}

/// ```typescript
/// linearChannel(start: number): number
/// ```
pub fn luminance_linear_channel(_start_1: f64) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "linearChannel")
}

/// ```typescript
/// contrastRatio(left: string, right: string): number
/// ```
pub fn contrast_ratio(_left_1: &str, _right_2: &str) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "contrastRatio")
}

/// ```typescript
/// readableTextColor(background: string): string
/// ```
pub fn readable_text_color(_background_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "readableTextColor")
}

/// ```typescript
/// isBadgeSnippetFormat(value: string): value is BadgeSnippetFormat
/// ```
pub fn is_badge_snippet_format(_value_1: &str) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isBadgeSnippetFormat")
}

/// ```typescript
/// repositoryFromRemote(url: string): string | undefined
/// ```
pub fn repository_from_remote(_url_1: &str) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "repositoryFromRemote")
}

/// ```typescript
/// isRepositoryPair(parts: string[]): parts is [string, string]
/// ```
pub fn is_repository_pair(_parts_1: &[String]) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isRepositoryPair")
}

/// ```typescript
/// repositoryParts(repository: string): [string, string]
/// ```
pub fn repository_parts(_repository_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "repositoryParts")
}

/// ```typescript
/// callback_151_46(part)
/// ```
pub fn repository_parts_callback_151_46(
    _part_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_151_46")
}

/// ```typescript
/// encodeSegment(value: string): string
/// ```
pub fn encode_segment(_value_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "encodeSegment")
}

/// ```typescript
/// callback_160_5(character)
/// ```
pub fn encode_segment_callback_160_5(
    _character_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_160_5")
}

/// ```typescript
/// escapeHtmlAttribute(value: string): string
/// ```
pub fn escape_html_attribute(_value_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "escapeHtmlAttribute")
}

/// ```typescript
/// badgeSnippet(repository: string, format: BadgeSnippetFormat, branch = "offing-badge"): string
/// ```
pub fn badge_snippet(
    _repository_1: &str,
    _format_2: &serde_json::Value,
    _branch_3: Option<&serde_json::Value>,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "badgeSnippet")
}

/// ```typescript
/// callback_180_13(part)
/// ```
pub fn badge_snippet_callback_180_13(
    _part_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_180_13")
}

/// ```typescript
/// mark(x: number, y: number, size = ICON): string
/// ```
pub fn mark(
    _x_1: f64,
    _y_2: f64,
    _size_3: Option<&serde_json::Value>,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "mark")
}

/// ```typescript
/// renderBadgeSvg(result: BadgeScan, expiredFailure = false, style: BadgeStyle = "flat"): string
/// ```
pub fn render_badge_svg(
    _result_1: &serde_json::Value,
    _expired_failure_2: Option<&serde_json::Value>,
    _style_3: Option<&serde_json::Value>,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "renderBadgeSvg")
}

/// ```typescript
/// renderCampaignBadge(merged: number, total: number): string
/// ```
pub fn render_campaign_badge(_merged_1: f64, _total_2: f64) -> crate::StubResult<String> {
    crate::stub(SOURCE, "renderCampaignBadge")
}

/// ```typescript
/// renderStatusBadge(name: string, { message, color }: BadgeState, style: BadgeStyle): string
/// ```
pub fn render_status_badge(
    _name_1: &str,
    _binding_2: &serde_json::Value,
    _style_3: &serde_json::Value,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "renderStatusBadge")
}
