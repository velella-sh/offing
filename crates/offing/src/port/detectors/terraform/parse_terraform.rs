//! Scaffold for `src/detectors/terraform/parse-terraform.ts`.

const SOURCE: &str = "src/detectors/terraform/parse-terraform.ts";

/// ```typescript
/// parseTerraformFile(contents: string): TerraformDeclaration[]
/// ```
pub fn parse_terraform_file(_contents_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "parseTerraformFile")
}

/// ```typescript
/// callback_81_40(attribute)
/// ```
pub fn parse_terraform_file_callback_81_40(
    _attribute_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_81_40")
}

/// ```typescript
/// callback_82_41(attribute)
/// ```
pub fn parse_terraform_file_callback_82_41(
    _attribute_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_82_41")
}

/// ```typescript
/// lineStartsOf(text: string): LineStarts
/// ```
pub fn line_starts_of(_text_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "lineStartsOf")
}

/// ```typescript
/// positionAt(starts: LineStarts, offset: number): { line: number; column: number }
/// ```
pub fn position_at(
    _starts_1: &serde_json::Value,
    _offset_2: f64,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "positionAt")
}

/// ```typescript
/// isIdentifierStart(character: string): boolean
/// ```
pub fn is_identifier_start(_character_1: &str) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isIdentifierStart")
}

/// ```typescript
/// isIdentifierPart(character: string): boolean
/// ```
pub fn is_identifier_part(_character_1: &str) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isIdentifierPart")
}

/// ```typescript
/// isCallStart(masked: string, index: number): boolean
/// ```
pub fn is_call_start(_masked_1: &str, _index_2: f64) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isCallStart")
}

/// ```typescript
/// stringEnd(text: string, open: number): number | undefined
/// ```
pub fn string_end(_text_1: &str, _open_2: f64) -> crate::StubResult<Option<f64>> {
    crate::stub(SOURCE, "stringEnd")
}

/// ```typescript
/// closingBrace(text: string, open: number): number | undefined
/// ```
pub fn closing_brace(_text_1: &str, _open_2: f64) -> crate::StubResult<Option<f64>> {
    crate::stub(SOURCE, "closingBrace")
}

/// ```typescript
/// skipOpaque(text: string, index: number): OpaqueSkip
/// ```
pub fn skip_opaque(_text_1: &str, _index_2: f64) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "skipOpaque")
}

/// ```typescript
/// scanCall(text: string, open: number): CallScan | undefined
/// ```
pub fn scan_call(_text_1: &str, _open_2: f64) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "scanCall")
}

/// ```typescript
/// isTypeConstraint(_name: "list" | "map", args: readonly string[]): boolean
/// ```
pub fn is_type_constraint(_name_1: &str, _args_2: &[String]) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isTypeConstraint")
}

/// ```typescript
/// interpolationExpression(contents: string): string | undefined
/// ```
pub fn interpolation_expression(_contents_1: &str) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "interpolationExpression")
}

/// ```typescript
/// skipBlanks(text: string, index: number, direction: 1 | -1): number
/// ```
pub fn skip_blanks(
    _text_1: &str,
    _index_2: f64,
    _direction_3: &serde_json::Value,
) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "skipBlanks")
}

/// ```typescript
/// isKeyContext(text: string, close: number): boolean
/// ```
pub fn is_key_context(_text_1: &str, _close_2: f64) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isKeyContext")
}

/// ```typescript
/// isLabelContext(text: string, open: number, close: number): boolean
/// ```
pub fn is_label_context(_text_1: &str, _open_2: f64, _close_3: f64) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isLabelContext")
}

/// ```typescript
/// stringContext(text: string, open: number, close: number): "value" | "key" | "label"
/// ```
pub fn string_context(_text_1: &str, _open_2: f64, _close_3: f64) -> crate::StubResult<String> {
    crate::stub(SOURCE, "stringContext")
}

/// ```typescript
/// readString(text: string, open: number, close: number, starts: LineStarts, found: TerraformLegacyDeclaration[]): void
/// ```
pub fn read_string(
    _text_1: &str,
    _open_2: f64,
    _close_3: f64,
    _starts_4: &serde_json::Value,
    _found_5: &[serde_json::Value],
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "readString")
}

/// ```typescript
/// readCall(text: string, open: number, nameStart: number, name: "list" | "map", base: number, starts: LineStarts, found: TerraformLegacyDeclaration[]): void
/// ```
pub fn read_call(
    _text_1: &str,
    _open_2: f64,
    _name_start_3: f64,
    _name_4: &str,
    _base_5: f64,
    _starts_6: &serde_json::Value,
    _found_7: &[serde_json::Value],
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "readCall")
}

/// ```typescript
/// callback_358_17(argument)
/// ```
pub fn read_call_callback_358_17(
    _argument_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_358_17")
}

/// ```typescript
/// readTemplate(contents: string, base: number, starts: LineStarts, found: TerraformLegacyDeclaration[]): void
/// ```
pub fn read_template(
    _contents_1: &str,
    _base_2: f64,
    _starts_3: &serde_json::Value,
    _found_4: &[serde_json::Value],
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "readTemplate")
}

/// ```typescript
/// readName(text: string, index: number, base: number, starts: LineStarts, found: TerraformLegacyDeclaration[]): number
/// ```
pub fn read_name(
    _text_1: &str,
    _index_2: f64,
    _base_3: f64,
    _starts_4: &serde_json::Value,
    _found_5: &[serde_json::Value],
) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "readName")
}

/// ```typescript
/// readExpression(expression: string, base: number, starts: LineStarts, found: TerraformLegacyDeclaration[]): void
/// ```
pub fn read_expression(
    _expression_1: &str,
    _base_2: f64,
    _starts_3: &serde_json::Value,
    _found_4: &[serde_json::Value],
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "readExpression")
}

/// ```typescript
/// readToken(text: string, index: number, base: number, starts: LineStarts, found: TerraformLegacyDeclaration[]): number | undefined
/// ```
pub fn read_token(
    _text_1: &str,
    _index_2: f64,
    _base_3: f64,
    _starts_4: &serde_json::Value,
    _found_5: &[serde_json::Value],
) -> crate::StubResult<Option<f64>> {
    crate::stub(SOURCE, "readToken")
}

/// ```typescript
/// readCode(text: string, base: number, starts: LineStarts, found: TerraformLegacyDeclaration[]): void
/// ```
pub fn read_code(
    _text_1: &str,
    _base_2: f64,
    _starts_3: &serde_json::Value,
    _found_4: &[serde_json::Value],
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "readCode")
}

/// ```typescript
/// prepareLegacy(contents: string): string | undefined
/// ```
pub fn prepare_legacy(_contents_1: &str) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "prepareLegacy")
}

/// ```typescript
/// callback_482_10(line)
/// ```
pub fn prepare_legacy_callback_482_10(
    _line_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_482_10")
}

/// ```typescript
/// parseTerraformLegacy(contents: string): TerraformLegacyDeclaration[]
/// ```
pub fn parse_terraform_legacy(_contents_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "parseTerraformLegacy")
}
