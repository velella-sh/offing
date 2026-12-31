# 0155: Define compatibility at the parser entry points

Date: 2026-12-31

## Decision

For Offing `v0.1.9` (`52da4272b3bb7ca75d0ce2c981af70c2c40c07d2`), use the Rust candidates behind the existing parser entry points, with the following compatibility checks before O2 adopts a dependency.

- **npm versions.** Use `node-semver` 2.2.0 behind an npm compatibility layer. Preserve the npm grammar, prerelease handling, minimum-version behavior and each call site's strict or coercing mode. Keep Python and Terraform parsing in their existing ecosystem paths. Test intersection independently of containment.
- **JSON and JSONC.** Use `jsonc-parser` 0.35.0 with explicit syntax options. Strict config disables comments, trailing commas and JSON5 extensions. Bun lockfiles allow comments and trailing commas only. Preserve strict JSON own-property semantics and keep a separate compatibility layer for the ordered, located diagnostics. Convert UTF-8 byte offsets to UTF-16 where the baseline reports JavaScript offsets.
- **TOML.** Use `toml_edit` 0.25.22+spec-1.1.0 to read values and locate source spans. Apply edits to the original bytes with its original newline policy. Keep acceptance tests for the pinned npm parser when moving to the Rust crate's TOML 1.1 grammar.

## Evidence and failing inputs

The out-of-tree probes compared against the locked npm packages. They used checked-in manifests and lockfiles and static input literals extracted from baseline tests. Values, acceptance, and diagnostics were compared separately.

### npm `semver` 7.8.6

Across 152 distinct version-like test strings, the native implementation differed on one exact-version acceptance check, five range acceptance checks, six minimum-version checks, six strings in the satisfaction matrix, and four strings in the intersection matrix. The matrix includes cross-ecosystem strings as boundary checks.

| Failing input | Observed difference |
| --- | --- |
| `0.1.0-beta2 \|\| >=1` from `tests/npm.test.ts` | npm `intersects(range, "0.x")` is false. Rust `allows_any` is true. |
| `2026.10.01` from `tests/guard.test.ts` | npm rejects it as a version and range. Rust accepts it and yields minimum `2026.10.1`. The guard fixture uses this as a data label. |
| `==3.9.*`, `~=3.9.0`, `<=3.9` in `tests/python-detector.test.ts`; `==3.11.*`, `~=3.11` in `tests/python.test.ts` | The crates disagree on range acceptance or satisfaction when fed the raw Python spelling. For example, npm admits `3.9.18` under `<=3.9` and the Rust crate excludes it. |
| `1.9.8 1.8.0` and `1.10.0-rc1` in `tests/terraform-version-files-parse.test.ts` | For the former npm returns no minimum and Rust returns `1.8.0`. For both, npm intersection with `1.x` is false and Rust reports an overlap. |

### npm `jsonc-parser` 3.3.1

The probe compared 101 distinct inputs in strict and comments-plus-trailing-commas modes. Acceptance agreed with explicit options. One accepted value and three strict diagnostics differed. The configured Rust JSONC path also agreed with `JSON.parse(stripJsonc(...))` on all five directly extractable `bun.lock` inputs in `tests/npm-detector.test.ts`, including the commented case and the malformed case.

| Failing input | Observed difference |
| --- | --- |
| `{"__proto__":true}` in `tests/config-validate.test.ts` | npm `jsonc-parser.parse` returns an object without an own `__proto__` key. Rust retains it, as does the baseline config test's `JSON.parse`. Keep that key visible to strict config validation. |
| Trailing comma after `"failOn": "high"` in `tests/config-validate.test.ts` | Rust defaults accept it. With strict options, Rust reports `TrailingCommasNotAllowed` at offset 20. npm reports two errors at offset 22 on the closing brace. |
| Truncated `tests/fixtures/fuzz/npm/{bun.lock,package-lock.json}.fixture` | Both reject the input. npm reports two closing-brace errors at EOF. Rust returns one `UnterminatedObject` error. |

### npm `smol-toml` 1.9.1

Of 161 distinct TOML inputs, both parsers accepted 142 and rejected 19. Their parsed values agreed after comparison as JSON. Serializing the Rust document changed ten accepted fixtures.

- **CRLF converted to LF.** This affected the version catalog in `tests/android-libs-toml.test.ts`, the Cargo manifest and Rust toolchain in `tests/rust-parse.test.ts`, and the line lookup in `tests/rust-toml-lines.test.ts`.
- **Final newline added.** This affected the `[project]` fixture in `tests/fix-python.test.ts`, the mise fixture in `tests/version-files.test.ts`, and four Cargo manifest or lockfile inputs in `tests/rust-parse.test.ts` covering dependency tables, local dependencies, and package arrays.
