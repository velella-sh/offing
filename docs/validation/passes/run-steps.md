---
title: Versions and images in run scripts
---

# Versions and images in `run` scripts

Measured for [#1829](https://github.com/velella-sh/offing/issues/1829). A match is a literal version or image that the detector extracts from a command in a `run` script. A match is false when the script does not install, select or run that version or image.

| Input | Workflow files | `run` scripts | Matches | False matches | Lifecycle findings | False findings |
|---|---|---|---|---|---|---|
| Pinned public corpus, 1657 repositories | 3473 | 15846 | 45 | 0 | 1 | 0 |
| Pinned sample, `benchmarks/run-step-sample.json` | 268 | 2284 | 191 | 0 | 141 | 0 |

The false-positive rate is 0 of 236 matches and 0 of 142 findings.

## How to reproduce

```bash
npm run build
OFFING_CORPUS_CACHE=~/.cache/offing-corpus npm run corpus:warm
OFFING_CORPUS_CACHE=~/.cache/offing-corpus node dist/benchmarks/run-step-matches.js
node dist/benchmarks/run-step-matches.js --sample
```

The script prints each match with its command. The counts above are the matches without a variable in the value; a variable is never judged.

## Limits

- The corpus runs only `docker run`: it holds no `nvm`, `fnm`, `volta`, `pyenv`, `rbenv`, `rvm` or NodeSource command. The sample exists for those, and was found with GitHub code search for the command names, so it is not a random sample of workflows.
- The review was done by an AI agent (Claude Code), who read each match against its command. It found two extraction errors that are fixed in the counts above: a PowerShell backtick continuation read as an image, and a backtick substitution read as a version.
- This measures precision only. Commands the detector does not read (see [Detectors](../../DETECTORS.md)) are not counted.
