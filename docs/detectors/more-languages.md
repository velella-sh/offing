# Lua and Perl detector

Detector id: `more-languages` · Parser: `src/detectors/more-languages/parse.ts` · Rules: `registry/infrastructure.json` in [Ebb](https://github.com/velella-sh/ebb) · Fixtures: `tests/fixtures/more-languages/`

## What it reads

- `*.rockspec`: a `lua` entry with a version in a dependency list (`"lua >= 5.1, < 5.4"`).
- `cpanfile`: `requires 'perl'` with a version, in dotted (`v5.26`) or decimal (`5.008001`) form.

## What it judges

The newest release line the constraint allows, when that line is past end of life: `lua ~> 5.1`, `lua >= 5.1, < 5.4`, `requires 'perl', '< 5.030'`.

## Limits

A minimum version alone (`lua >= 5.1`, `requires 'perl', '5.008'`) produces no finding, because it also allows a supported release. Neither file is evaluated, and computed versions are not read.
