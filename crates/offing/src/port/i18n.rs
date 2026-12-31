//! Scaffold for `src/i18n.ts`.

const SOURCE: &str = "src/i18n.ts";

/// ```typescript
/// column(index: 0 | 1 | 2 | 3 | 4): Catalog
/// ```
pub fn column(_index_1: f64) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "column")
}

/// ```typescript
/// callback_12_34([message, translations])
/// ```
pub fn column_callback_12_34(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_12_34")
}

/// ```typescript
/// isCatalog(code: string): code is keyof typeof CATALOGS
/// ```
pub fn is_catalog(_code_1: &str) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isCatalog")
}

/// ```typescript
/// setLanguage(code: string): void
/// ```
pub fn set_language(_code_1: &str) -> crate::StubResult<()> {
    crate::stub(SOURCE, "setLanguage")
}

/// ```typescript
/// t(message: string, values: Readonly<Record<string, string | number>> = {}): string
/// ```
pub fn t(_message_1: &str, _values_2: Option<&serde_json::Value>) -> crate::StubResult<String> {
    crate::stub(SOURCE, "t")
}

/// ```typescript
/// callback_27_61(match, name: string)
/// ```
pub fn t_callback_27_61(
    _ts_match_1: &serde_json::Value,
    _name_2: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_27_61")
}

/// ```typescript
/// environmentLanguage(env: NodeJS.ProcessEnv): string
/// ```
pub fn environment_language(_env_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "environmentLanguage")
}

/// ```typescript
/// takeLanguageFlag(args: readonly string[], limit: number): { args: string[]; flag: string | undefined }
/// ```
pub fn take_language_flag(
    _args_1: &[String],
    _limit_2: f64,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "takeLanguageFlag")
}

/// ```typescript
/// callback_40_29(argument, index)
/// ```
pub fn take_language_flag_callback_40_29(
    _argument_1: &serde_json::Value,
    _index_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_40_29")
}

/// ```typescript
/// isTranslatable(args: readonly string[], known: boolean): boolean
/// ```
pub fn is_translatable(_args_1: &[String], _known_2: bool) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isTranslatable")
}

/// ```typescript
/// callback_66_26(argument)
/// ```
pub fn is_translatable_callback_66_26(
    _argument_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_66_26")
}

pub mod commands;

pub mod doctor;

pub mod help;

pub mod messages;

pub mod setup;

pub mod types;
