# Check a Markdown answer for lifecycle risks

```sh
offing check-snippet --markdown answer.md
cat answer.md | offing check-snippet --markdown - --json
```

Offing checks the same bytes from a regular file or stdin. Markdown is the default
report format. [JSON v1](../schemas/answer-check.v1.schema.json) carries the same
source locations and outcomes. `offing check-snippet --path Dockerfile` continues
to check a single file snippet from stdin.

- Use backtick or tilde fences with a language such as `dockerfile`, `github-actions`,
  `python`, `typescript` or `go.mod`. Workflow and Kubernetes YAML can be recognized
  from their structure. Use `file=.github/workflows/ci.yml` to label workflow YAML
  explicitly. Valid virtual names label the report. The scanner uses its own
  staging paths inside temporary directories.
- Use shell fences or standalone/inline command examples for recognized registry
  installs such as `npm install request@2.88.2`, and runtime examples such as
  `nvm use 16`. These are parsed as data. Offing never invokes the commands.
  Shell compositions, local package paths and unsupported commands get separate
  coverage entries.
- Unclosed or unknown fences, ambiguous installation prose and historical examples
  get their own skipped entries. A mixed shell block can contain both checked
  and skipped entries. `no-data` means Ebb has no lifecycle rule for the package.
  `version-dependent` means a version is needed to determine applicability.
  `no-lifecycle-evidence` indicates a typed block completed without findings.
- Reports include the Ebb data version, evidence sources and available replacement
  guidance. They omit the input filename, raw answer, raw command text and headings.
  Locations include the one-based document line and, where applicable, the
  one-based line within the block. The coverage counts are per block. A block with
  both a completed check and an error contributes to both counts.

The input limit is 1,000,000 bytes. Oversized, unreadable or invalid requests exit
2. Offing reports at most 100 blocks and 300 coverage entries. A truncated report exits 3, and a
block evaluation error exits 5 with any other results preserved. Completed checks
exit 0, including checks with lifecycle findings.

[Shared extraction and source mapping](ANSWER_CHECK_CONTRACT.md)
