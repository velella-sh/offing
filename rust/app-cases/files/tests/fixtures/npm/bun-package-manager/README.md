# Bun package manager pins

| Fixture | Top-level `packageManager` | Expected |
| --- | --- | --- |
| `match/` | `bun@1.0.0` | One `deno.bun.runtime.eol-1.0` finding on line 3 of `package.json` |
| `clean/` | `bun@1.1.0` | No findings, even with an older pin nested under `config` |
