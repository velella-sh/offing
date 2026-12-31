# Recording of the TypeScript CLI

`app-cases/` holds what the Offing 0.1.9 CLI does, recorded by rust-anything 6.5.0. The Rust port must give the same output, exit codes and files.

| File | What it is |
| --- | --- |
| `cases.mjs` | every recorded command line, its environment and the fixtures it reads |
| `record.mjs` | builds the pinned CLI and records the cases |
| `reset.mjs`, `dump.mjs` | run before and after every case, in a replay too: restore the fixture names, create a Git repository and an image archive, print the Git state |
| `stdin.mjs` | lets a recorded `mcp` or `lsp` session wait for each answer, because the TypeScript servers stop when their input ends |
| `later.mjs` | moves the clock of the TypeScript CLI 400 days forward |

Record and replay on Linux with Node.js 24:

```bash
npm install --global rust-anything@6.5.0
node rust/record.mjs build
node rust/record.mjs record
rust-anything app replay .
rust-anything app replay . --build "node --import $PWD/rust/later.mjs --import $PWD/rust/stdin.mjs $PWD/rust/.original/dist/src/cli.js"
```

Replay a Rust build with `rust-anything app replay . --build target/release/offing`, and one case with `--case <name>`.

- The code and its data are pinned to the commit of tag `v0.1.9`. A Rust build must embed the Ebb data of that commit's lockfile.
- `app record` also runs every `offing` command it finds in a repository's documentation, with your real home folder. Always record through `record.mjs`, which records from a folder without documentation.
- Timestamps, durations, the age of the data and the build date of an attestation are not compared by value.

## Not recorded

Port the unit tests of these instead.

| What | Why |
| --- | --- |
| `scan <owner>/<repo>`, `scan --action-tree`, `scan --image-pull`, `fleet` on a real organization or pins, `fix --lockfile`, `fix --check-inputs`, every `--pr`, `upgrade` of a package, `data update` online, `policy` with a remote reference | need the network |
| `campaign run`, `publish`, `refresh` and `track` beyond a usage error; `autopilot --test-only --container` and a replay past its start; `migrate --agent` | need Docker, a Git host or an agent |
| `guard` when it lets the package manager run | runs a real installation |
| `fix` without `--actions`, `fix --runtime`, `autopilot --dry-run`, the first run without `--as-of`, `check-snippet --json` for an image, the MCP tools `stack_context` and `check_snippet` for an image | the answer follows the clock and there is no date option |
| the scan cache, `prompt` with a filled cache, `init --agent-memory` | file names hold a hash of the absolute folder path |
| `hook session-start` with a stack, `usage --session` with a session | need that cache or memory |
| `proof verify` and `attest check` of a signed bundle, `release-gate --attestation` | need a valid proof or signature |
| `scan --interactive` in a terminal | needs a terminal |

## Rust scaffold

The workspace has an `offing` library and a placeholder `offing` executable. [PLAN.md](PLAN.md) assigns
the baseline modules to packages. For each TypeScript file, its Rust module is under
`crates/offing/src/port/` with snake_case path components. The stubs carry TypeScript signatures and
return `Unimplemented`. Shared contracts are in `crates/offing/src/types.rs`. Package-local shapes
can start as JSON values and be refined by the owner. The seed script is a one-time tool and refuses
to overwrite a module.

## Ebb data for replay builds

The normal build uses the crates.io `velella-ebb` dependency pinned at `0.4.0-alpha.2`. Replay data
comes from the npm `@velella/ebb` package pinned at `0.3.4` by the v0.1.9 lockfile. Use Node.js 24.

```bash
npm ci
node rust/record.mjs build
node rust/prepare-ebb-replay.mjs rust/.original/ebb-replay.json
OFFING_REPLAY_EBB_DATA="$PWD/rust/.original/ebb-replay.json" cargo test --locked
OFFING_REPLAY_EBB_DATA="$PWD/rust/.original/ebb-replay.json" cargo build --release --locked
```

The preparation script uses the baseline's bundled loader, bypassing its downloaded-data cache.
It extracts decoded data and bundled metadata to a local file. Cargo embeds that file only while
`OFFING_REPLAY_EBB_DATA` is set. Keep the environment variable unset for normal and release builds.
The owner of the data access module will wire `offing::replay_data::embedded()` into the data
access path before the application replay gate. Exercise the opt-in loader test in the meantime.

## Module recordings

Package tests can run against the TypeScript definition before the rest of the Rust program is
available. Build the v0.1.9 oracle as above and provide a JSON input array with a unique `id` and an
`input` for each case. Export `run(input, importOriginal)` from a trusted local JavaScript adapter.
Call the target TypeScript export through `await importOriginal("relative/source-file.js")`.
Inject fixture time, filesystem or host responses at module boundaries through the adapter inputs.

```bash
node rust/record-module.mjs rust/module-cases/scaffold.mjs \
  rust/module-cases/scaffold.inputs.json /tmp/offing-scaffold-recording.json
cargo test --locked --test differential
```

The writer creates a new file to avoid overwriting a checked-in recording by accident. Review a new
recording before replacing an older one. The Rust package test calls `offing::differential::replay`
with that file and a closure that invokes the Rust module directly. Return an `Outcome` for a JSON
answer, JavaScript `undefined`, or an error with name, message and optional code. The comparison
checks array order and JSON values. Return a string for comparisons where the actual bytes matter,
such as reports and patches. Treat an adapter or unwired-stub failure as an adapter error so it cannot
match a recorded product error. The scaffold fixture exercises the protocol and the pinned module import.
