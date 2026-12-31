//! Scaffold for `src/upgrade/command.ts`.

const SOURCE: &str = "src/upgrade/command.ts";

/// ```typescript
/// renderUpgradeIssue(issue: UpgradeIssue): string
/// ```
pub fn render_upgrade_issue(_issue_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "renderUpgradeIssue")
}

/// ```typescript
/// renderUpgradeReport(report: UpgradeReport): string
/// ```
pub fn render_upgrade_report(_report_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "renderUpgradeReport")
}

/// ```typescript
/// parseUpgradeArgs(args: string[])
/// ```
pub fn parse_upgrade_args(_args_1: &[String]) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "parseUpgradeArgs")
}

/// ```typescript
/// renderOutput(report: UpgradeReport, format: string, theme: string): string
/// ```
pub fn render_output(
    _report_1: &serde_json::Value,
    _format_2: &str,
    _theme_3: &str,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "renderOutput")
}

/// ```typescript
/// upgradeOptions(args: string[])
/// ```
pub fn upgrade_options(_args_1: &[String]) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "upgradeOptions")
}

/// ```typescript
/// upgradeCheck(args: string[]): Promise<number>
/// ```
pub fn upgrade_check(_args_1: &[String]) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "upgradeCheck")
}

/// ```typescript
/// usage(message?: string): number
/// ```
pub fn usage(_message_1: Option<&str>) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "usage")
}
