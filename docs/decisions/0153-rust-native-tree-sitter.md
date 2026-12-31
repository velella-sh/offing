# 0153: Use native tree-sitter with UTF-16 output positions

Date: 2026-12-31

## Decision

O5 should use native tree-sitter for the seven grammar choices at Offing `v0.1.9` (`52da4272b3bb7ca75d0ce2c981af70c2c40c07d2`). Keep parser and edit internals in UTF-8 bytes. Convert positions at the output boundary to the baseline's one-based lines and UTF-16 columns. Retain the file-size limit, parse deadline and fallback behavior. Check final usage matches and ordering in the O5 replay.

## Evidence

The out-of-tree probe ran the unchanged `src/usage/queries/*.scm` with the same grammar routing and query concatenation as the baseline. It compared pattern IDs, capture names, kinds, texts, ranges, match order and the parse-error flag with the vendored runtime from `@vscode/tree-sitter-wasm` 0.3.1. Inputs were tracked source files in `tests/fixtures/`, including all six `usage-parity` files, and statically extracted inline files in the usage and symbol tests.

| Grammar | Native crate and version | Inputs | Vendored matches |
| --- | --- | ---: | ---: |
| JavaScript | `tree-sitter-javascript` 0.25.0 | 130 | 1,313 |
| TypeScript | `tree-sitter-typescript` 0.23.2 | 36 | 340 |
| TSX | `tree-sitter-typescript` 0.23.2 | 3 | 12 |
| Python | `tree-sitter-python` 0.25.0 | 189 | 1,015 |
| Go | `tree-sitter-go` 0.25.0 | 10 | 25 |
| Java | `tree-sitter-java` 0.23.5 | 14 | 35 |
| C# | `tree-sitter-c-sharp` 0.24.0 | 14 | 57 |

The `tree-sitter` runtime was 0.27.3. All 396 inputs and 2,797 ordered matches agreed after converting byte offsets to UTF-16. This compares the query frontend. Binding resolution, fallback behavior, and final report bytes still require O5's end-to-end replay.

## Failing inputs with raw byte offsets

For `unicode.ts` in `tests/usage-js.test.ts`, the `"héllo 😀"` capture ends at native byte offset 27 and vendored UTF-16 offset 24. For `unicode.py` in `tests/usage-python.test.ts`, the same capture ends at 21 and 18. Passing byte offsets through as columns shifts the subsequent import and call evidence. The UTF-16 conversion produced parity on both inputs.

The raw byte offsets also differ in `tests/fixtures/npm/node-sass-deprecated/negative/src/mention.ts` and `tests/fixtures/npm/types-stubs/negative/src/mention.ts`. Their `note` captures start at byte offsets 81 and 83, or UTF-16 offsets 79 and 81.
