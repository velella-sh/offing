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
