//! Scaffold for `src/detectors/python/parse-notebook.ts`.

const SOURCE: &str = "src/detectors/python/parse-notebook.ts";

/// ```typescript
/// installWords(command: string): string[]
/// ```
pub fn install_words(_command_1: &str) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "installWords")
}

/// ```typescript
/// addInstall(notebook: Notebook, manager: string, word: string, source: NotebookLine): void
/// ```
pub fn add_install(
    _notebook_1: &serde_json::Value,
    _manager_2: &str,
    _word_3: &str,
    _source_4: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "addInstall")
}

/// ```typescript
/// readCommand(notebook: Notebook, text: string, source: NotebookLine): void
/// ```
pub fn read_command(
    _notebook_1: &serde_json::Value,
    _text_2: &str,
    _source_3: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "readCommand")
}

/// ```typescript
/// openQuote(open: string, text: string): string
/// ```
pub fn open_quote(_open_1: &str, _text_2: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "openQuote")
}

/// ```typescript
/// readCell(notebook: Notebook, lines: readonly NotebookLine[]): void
/// ```
pub fn read_cell(
    _notebook_1: &serde_json::Value,
    _lines_2: &[serde_json::Value],
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "readCell")
}

/// ```typescript
/// callback_86_28(line)
/// ```
pub fn read_cell_callback_86_28(
    _line_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_86_28")
}

/// ```typescript
/// cellLines(source: Node, cell: number, lineAt: (offset: number) => number): NotebookLine[]
/// ```
pub fn cell_lines(
    _source_1: &serde_json::Value,
    _cell_2: f64,
    _line_at_3: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "cellLines")
}

/// ```typescript
/// lineFinder(contents: string): (offset: number) => number
/// ```
pub fn line_finder(_contents_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "lineFinder")
}

/// ```typescript
/// callback_137_10(offset)
/// ```
pub fn line_finder_callback_137_10(
    _offset_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_137_10")
}

/// ```typescript
/// kernelVersion(root: Node, lineAt: (offset: number) => number): Notebook["kernel"]
/// ```
pub fn kernel_version(
    _root_1: &serde_json::Value,
    _line_at_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "kernelVersion")
}

/// ```typescript
/// parseNotebook(contents: string): Notebook | undefined
/// ```
pub fn parse_notebook(_contents_1: &str) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "parseNotebook")
}
