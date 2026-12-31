# 0154: Replace computed imports with built-in dispatch

Date: 2026-12-31

## Decision

Use Rust modules and static dispatch. This decision needs no compatibility crate. The probe used TypeScript 5.9.3 for the source inventory and Node 22.23.1 for the Offing `v0.1.9` reference (`52da4272b3bb7ca75d0ce2c981af70c2c40c07d2`).

- **Commands (O11).** Use one ordered registry for dispatch, help, completions, and flag validation. Call linked functions only on the selected command path. Port the bundled driver conformance runner to a Rust function using the existing driver interface. Preserve the edit, scope and timeout cases and the explicit trusted-command path.
- **Agent hooks (O11).** Use one static table in filename order for setup and host listing, with direct lookup on the per-edit path. Preserve the stable and beta labels, host-specific responses, fail-open behavior and deadlines. Test registry validation with injected Rust entries. Bundled host modules can be added at build time.
- **Auto-merge (O9).** Link config and the ordered O8 fixer registry directly. Pass a filtered replanner and the GitHub client through the existing boundaries. Compare the ordered `[path, diff]` pairs to catch an unapproved edit hidden by a combined patch label. Keep the receipt and required-check gates.

## Evidence and failing inputs

An AST inventory found 55 literal imports and one computed import under `commands/` (the `drivers test` conformance URL), and 11 literal imports and one computed import under `agent-hooks/` (the host module URL). `action-auto-merge.ts` had zero dynamic imports. Its fixer dependency already uses a generated static registry with 21 entries, and the codemod code's two Ebb data imports use literal paths.

| Input | Result or porting failure |
| --- | --- |
| Generated command registry and `drivers test replay` | All 53 command entries agreed in count, uniqueness and order. The baseline replay passed edit, scope and timeout. Removing the conformance loader without a linked runner would leave this command without its test implementation. |
| The 31 JSON inputs under `tests/fixtures/agent-hooks/` | Static host IDs matched the baseline resolver for every input. The ordered IDs were `claude-code`, `cline`, `codex`, `copilot`, `cursor`, `devin`, `gemini`. |
| `zed.js` and `broken.js` in `tests/agent-hooks-registry.test.ts` | The test-directory loader discovers a newly dropped module and refuses a module without `hostHook`. A compiled table cannot discover arbitrary JavaScript files. Use an injected table for these test cases and retain the shipped CLI's invalid-host responses. The probe also observed that the built-in resolver rejects an unknown well-formed `zed` ID with `ERR_MODULE_NOT_FOUND` and returns undefined for `../codex`. |
| `a.js` with full diff `both edits` and allowed-only diff `one edit` in `tests/action-auto-merge.test.ts` | Comparing only the `node-renames` patch label misses the excluded fixer. The baseline replan detects it. The same test file covers missing and failed receipts and a mismatched pushed commit. |

The probes exercised the shipped baseline and checked the registry shape. Rust CLI and Action replay remain gates for O11 and O9.
