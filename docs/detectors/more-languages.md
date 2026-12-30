# Haskell, Julia, Lua, and Perl detector

Detector id: `more-languages` · Parser: `src/detectors/more-languages/parse.ts` · Rules: `registry/infrastructure.json` and `registry/haskell.json` in [Ebb](https://github.com/velella-sh/ebb) · Fixtures: `tests/fixtures/more-languages/`

## What it reads

- `*.rockspec`: a `lua` entry with a version in a dependency list (`"lua >= 5.1, < 5.4"`).
- `cpanfile`: `requires 'perl'` with a version, in dotted (`v5.26`) or decimal (`5.008001`) form.
- `stack.yaml`: `compiler`, `resolver`, or `snapshot` written as `ghc-X.Y.Z`.
- `*.cabal`: the GHC versions in `tested-with`.
- `Project.toml`: `julia` under `[compat]`.
- `Manifest.toml`: `julia_version`.

## What it judges

The newest release line the constraint allows, when that line is retired: `lua ~> 5.1`, `requires 'perl', '< 5.030'`, `tested-with: GHC == 9.2.8`, `julia = "~1.6"`. An exact GHC or Julia pin is judged as written. GHC series are reported as deprecated, which is what the GHC project states.

## Limits

A minimum version alone (`lua >= 5.1`, `requires 'perl', '5.008'`) produces no finding, because it also allows a supported release; so does `julia = "1.6"`, which Julia reads as `^1.6`. A Stackage `lts-` or `nightly-` snapshot is not mapped to a GHC version. No file is evaluated, and computed versions are not read.
