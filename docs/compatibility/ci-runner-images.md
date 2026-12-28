---
title: CI runner images detector
---

# CI runner images detector

The detector's supported declarations, what it reports, what it intentionally does not judge, and the false-positive boundaries. The matrix and policy it belongs to are on [Compatibility](../COMPATIBILITY.md).

## CI runner images detector

The `ci-images` detector is **supported**: its level is recorded as `stable` in `benchmarks/thresholds.json`. 98 public repositories are pinned for it (see [the corpus](../validation/ecosystems.md#ci-runner-images-corpus)), 67 of them selected blind (68%); precision and recall are enforced. Its lifecycle rules are in `registry/ci-images.json` and ship in the [data bundle](../DATA.md). Bundled rules include the scheduled removals of the macOS 14 Sonoma and Ubuntu 22.04 hosted images, citing the [Microsoft-hosted image deprecation schedule](https://learn.microsoft.com/azure/devops/pipelines/agents/hosted-deprecation-schedule). A label is a finding only when a reviewed rule covers it. Scans read that bundled registry only.

### Supported files and declarations

| File | Declaration read | Notes |
| --- | --- | --- |
| `azure-pipelines.yml` | Literal `pool.vmImage` on the pipeline, a stage, or a job | The label is matched when it is `ubuntu-<version>`, `macos-<version>`, or `windows-<version>`, compared case-insensitively. |
| `.gitlab-ci.yml` | Root and job `image` values, including an image object's `name`, and image values in `services` | A literal image is judged by the software inside it. |
| `.circleci/config.yml` | `docker.image` and `machine.image` under `jobs` and `executors`, and string values under `orbs` | A literal image is judged by the software inside it. Orbs, dynamic values, and floating aliases are unclassified. |
| `Jenkinsfile` | `docker { image '…' }`, `agent { docker '…' }`, and `docker.image('…')` | Read as text; Groovy is never run. Interpolated and concatenated strings are dynamic; a variable argument is ignored. |
| `bitbucket-pipelines.yml` | The root `image`, and `image` (or `image.name`) under `definitions` and `pipelines` | Pipes are not images. |
| `.travis.yml` | `node_js`, `python`, `rvm`, `php`, `go`, `jdk`, and `dist`, also in `jobs.include` and `matrix.include` | A version is judged as the official image of that runtime; `dist` as `ubuntu`. `jdk` is always unclassified. |
| `.buildkite/*.yml`, `.buildkite/*.yaml` | Step `image` and the Docker plugin's `image`, including group steps | |
| `.woodpecker.yml`, `.woodpecker.yaml`, `.woodpecker/*.yml`, `.woodpecker/*.yaml` | `image` of `steps`, `pipeline`, `services`, and `clone` entries | |
| `.drone.yml` | The same, in every document of the file | |
| `cloudbuild.yaml`, `cloudbuild.yml`, `cloudbuild.json` | `steps[].name` | `$_NAME` substitutions are dynamic. |

Only the file names above are read. Files are found by walking the repository up to eight directories deep, to at most 500 files. Symbolic links are not followed, and `.git`, `node_modules`, `vendor`, `dist`, `build`, `bin`, `obj`, `target`, `.venv`, `venv`, `fixtures`, `__fixtures__`, and `testdata` are skipped. No CI system is run, and nothing is fetched.

### What it reports

- An Azure `pool.vmImage` whose family and numeric version a rule's Package URL and `vers` range contain. The finding is the value's line. It carries the rule's source, replacement, deadline, and migration guidance when the rule has it. Every matching rule is reported.
- A literal image, or Travis CI runtime version, whose tag names a release a [container detector](../detectors/container.md) rule covers. The finding carries that rule and says it is about the software inside the image, not that the CI service retired anything. `cimg/` and `circleci/` `node`, `python`, `php`, and `ruby` images are judged as the Docker Hub image of that runtime.
- Nothing for an orb, a supported image, or an Azure label no rule covers. An unclassified reference is not a finding.

### What it intentionally does not judge

- Whether GitLab or CircleCI will retire a job image. Decision 0014 records no authoritative GitLab source, and CircleCI rules need an image-specific notice.
- Images no rule covers, such as a private image or a CircleCI `machine.image` label. They are unclassified, never healthy.
- `latest`, `ubuntu-latest`, `macos-latest`, `windows-latest`, and other `*-latest` or `:latest` aliases. `cimg/<name>:current` is floating too.
- Dynamic values: `$IMAGE`, `${IMAGE}`, `$(vmImage)`, `<< parameters.image >>`, `<< pipeline.parameters.image >>`, and any value that contains `$` or `<<`.
- Azure labels outside `ubuntu-`, `macos-`, and `windows-` plus a numeric version, including `ubuntu-22.04-arm64` and `windows-2025-vs2026`.
- A pool written as a string, a pool `name` without `vmImage`, containers, resources, and `strategy.matrix` `vmImage` entries.
- CircleCI workflow executor references, `resource_class`, descriptions, and a job that only names an orb executor.
- Comments, unrelated keys, unresolved YAML aliases, merge keys, non-string values, and malformed YAML.
- Vulnerability advisories. A newer image existing is not a lifecycle finding.

### Known limits and false-positive boundaries

- An Azure label is reported when a rule matches the text, including a pipeline the project no longer runs, and including a self-hosted agent that reuses a hosted label string. Offing does not ask Azure DevOps which pipeline is active.
- Image references that are unclassified name the file and line. A tag that names no release line, such as `node:lts`, is unclassified.
- Malformed YAML produces no declarations from that file, never a partial result, and no error is raised. A file over 1 MiB yields nothing, and a single value over 4,096 characters is skipped.
- The eight-level and 500-file limits are silent. Files beyond them, and any under a skipped directory, are not scanned.
