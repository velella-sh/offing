# Infrastructure detector coverage recording

This document records the package-owned coverage boundary for the Wave 2
`infra-detectors` Rust port against the `v0.1.9` oracle
(`52da4272b3bb7ca75d0ce2c981af70c2c40c07d2`). The final `ScanCoverage` report is
assembled by the shared engine (`src/engine/discover.ts`, `src/engine/report.ts`)
and is handed to integration below rather than implemented in this package.

## Reproduce

Build the clean baseline oracle, then record the committed inputs with Node.js
`v24.24.0`:

```bash
node rust/record.mjs build
rm -f rust/module-cases/infra.json
PATH="/opt/homebrew/Cellar/node@24/24.24.0_1/bin:$PATH" node rust/record-module.mjs \
  rust/module-cases/infra.mjs \
  rust/module-cases/infra.inputs.json \
  rust/module-cases/infra.json
```

The recording contains 857 cases. `rust/module-cases/infra.mjs` calls the
oracle through `importOriginal`; `rust/module-cases/infra-rules.json` holds the
canonicalized selected registries used by the fixture detector cases.

Replay on the Rust side:

```bash
cargo test --locked --test infra_differential
OFFING_REPLAY_EBB_DATA="$PWD/rust/.original/ebb-replay.json" \
  cargo test --locked --test infra_differential
cargo test --locked --test infra_regressions
```

## Package boundary cases

| Area | Case IDs | What is compared with the oracle |
| --- | --- | --- |
| Inputs contract | `0826`–`0830` | `detector.inputs` for Kubernetes, Terraform, Serverless, Shell and Nix/Bazel: `fileNames`, `extensions`, `directories`, and absent optional fields. |
| Candidate files | `0831` | Kubernetes `candidateFiles` on a fixture with manifests, kustomizations, helmfiles, a chart and its direct `templates/*.yaml`, `Chart.lock`, nested `charts/`, `templates/sub/`, skipped directories and a non-YAML file. Candidate order, kinds and ignored boundaries are compared exactly. |
| Positive and ignored scans | `0832`, `0834`, `0836`, `0838`, `0840` | Each detector scans a fixture with a positive declaration, a no-finding file, ignored files in skipped directories or extensions, and nested boundary files. Findings, locations and order come from the oracle. |
| Empty scans | `0833`, `0835`, `0837`, `0839`, `0841` | The same fixtures contain no matching declarations, only ignored positive-looking files, and return an empty finding list with no unclassified references. |
| YAML tags | `0811`–`0818`, `0822`–`0824` | `!!str` and custom tags on Kubernetes `apiVersion`/`kind`, Shell `shell`, Serverless `provider.runtime` and SAM `Runtime`, including line numbers, rejection of custom Serverless tags, and the tagged manifest detector findings. |
| YAML tag scanner edges | `0842`–`0857` | Multiline quoted line continuation, apostrophes/colons inside plain scalars, block scalar headers with anchors/tags/quoted keys, tags on mapping keys with sibling keys, sequence-item mapping tags, Kubernetes List item tags, custom Shell tags, and failed `!!int` conversions rejected by Serverless. |
| UTF-16 HCL and Terraform lines | `0819`–`0821`, `0825` | `parseTf` long comment line, `prepareHcl` comment and string masking (`# é😀` masks to five spaces), and the detector finding at line 2. |

Kubernetes exports `candidateFiles` in the baseline, so its candidate walk is
recorded directly. Serverless, Shell, Terraform and Nix/Bazel keep their
candidate walkers private; their candidate selection is observable through the
detector scans above together with the recorded `inputs` contract. The Rust
tests in `crates/offing/tests/infra_regressions.rs` assert the same boundaries.

## Final report coverage handoff to integration

`ScanCoverage` (`ecosystems`, `filesRead`, `unsupportedFiles`, `truncated`) is
produced by the shared engine and detector registry wiring. Those shared
modules and wiring are outside this PR and remain integration-owned.

The checked-in fixture `rust/module-cases/infra-coverage-fixture.json` provides
two file trees and the oracle expected values:

- `fixtures.positive`: positive Kubernetes, Terraform, Serverless (Terraform
  and Serverless Framework), Shell and Nix/Bazel declarations, one no-finding
  manifest, and files under `node_modules/` and `dist/` that must be ignored.
- `fixtures.empty`: files that trigger no detector findings, including positive
  looking files under `node_modules/`, `fixtures/`, `testdata/` and `dist/`.

Package acceptance for the fixture is already asserted by
`infra_regressions::coverage_handoff_fixture_matches_package_detectors`:
`expectedPackageFindings` matches the combined findings of the five package
scanners for both fixtures.

Integration acceptance criteria once the engine wiring lands:

1. Materialize each fixture tree and run the five detectors with the active
   registries. Findings must equal `expectedPackageFindings` (`positive`: the
   six listed findings; `empty`: none).
2. Build the final scan report and compare `coverage` with `expectedCoverage`:
   - both fixtures: `ecosystems` equals
     `["kubernetes", "nix-bazel", "serverless", "shell", "terraform"]`;
   - `positive`: `filesRead` equals the seven listed files (the `node_modules/`
     and `dist/` files are absent) and `unsupportedFiles` is empty;
   - `empty`: `filesRead` equals the six listed files (the `node_modules/`,
     `fixtures/`, `testdata/` and `dist/` files are absent) and
     `unsupportedFiles` is empty.
3. Run the detector conformance check: no detector reads a path outside its
   recorded `inputs` contract (`0826`–`0830`).
4. Report output and CLI wiring are checked by the integration owner against
   the same fixture; this package does not change `engine/discover` or
   `engine/report`.

These expected coverage values were produced with the `v0.1.9` oracle's
`listRepositoryFiles` and `buildScanCoverage` on the same fixture trees.
