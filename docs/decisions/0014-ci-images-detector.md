# 0014 — Detect retired CI runner images

Status: accepted

Amended for 0.1.7 ([#1830](https://github.com/velella-sh/offing/issues/1830)): GitLab CI and CircleCI images are judged by the software inside them. The first version left them unjudged because no GitLab source retires an image. That is still true, but an image tagged `node:14` runs an ended runtime whoever pulls it, so the finding is about the runtime or base image and never says that GitLab or CircleCI removed anything.

Amended for 0.1.7 ([#1834](https://github.com/velella-sh/offing/issues/1834)): the detector also reads literal images in Jenkins, Bitbucket Pipelines, Travis CI, Buildkite, Woodpecker, Drone and Cloud Build files, and Travis CI runtime versions, and judges them the same way. A `Jenkinsfile` is read as text and Groovy is never evaluated. The files and their limits are listed on [the compatibility page](../compatibility/ci-runner-images.md).

Offing will add a `ci-images` detector for CI configuration in GitLab CI, CircleCI, and Azure Pipelines. It reports image lifecycle risks at the file and line of the declaration and provides migration context from reviewed registry rules: retirements of the platform's own images that its authoritative documentation states, and the end of life of the software inside a container image. It follows the existing [detector SDK](../DETECTORS.md) and [v2 registry](0004-registry-v2.md); it adds no engine behavior or scan-time network access.

## What the platforms say about image lifecycle

- **Azure Pipelines hosted images have explicit retirement schedules.** Microsoft's [hosted image deprecation schedule](https://learn.microsoft.com/azure/devops/pipelines/agents/hosted-deprecation-schedule) names affected hosted images, deprecation and removal dates, and recommended replacement labels. These dated notices are evidence for rules; the general list of available images is not evidence that another image has retired.
- **CircleCI images have explicit deprecation notices.** CircleCI's [machine and convenience image lifecycle guide](https://circleci.com/docs/guides/execute/machine-convenience-image-lifecycle/) says machine-image announcements name affected images, brownout dates, and end-of-life dates. The image-family support policies describe lifecycle processes, not a retirement date for every image. A rule therefore needs an official, dated CircleCI deprecation announcement identifying the affected image and its deadline; a general support policy or image age is not sufficient.
- **GitLab does not retire job images.** There is no authoritative GitLab lifecycle source, so a GitLab CI image string is never evidence that GitLab retired or deprecated that image. A future rule about GitLab's own images needs an official GitLab source explicitly stating the status and date.
- **A newer or current image does not make an older image retired.** Offing never infers lifecycle status from popularity, a newer label, naming, or a migration recommendation without an authoritative lifecycle statement.

## What the detector reads and judges

| Declaration | Files | Judged? |
|---|---|---|
| Root/default and job-level `image:` values, and image values in `services:` entries | `.gitlab-ci.yml` | Yes, for a literal image, with the container detector's image rules. |
| `docker.image` in local executor, job, and executor declarations | `.circleci/config.yml` | Yes, for a literal image, with the container detector's image rules. `cimg/` and `circleci/` `node`, `python`, `php`, and `ruby` images are judged as the Docker Hub image of that runtime, because their tags name its release. |
| `machine.image` in the same places | `.circleci/config.yml` | Yes, only for a label covered by a reviewed CircleCI rule. |
| Orb references in `orbs:` | `.circleci/config.yml` | No. The reference is parsed and returned as unclassified; its version is not an image lifecycle claim. |
| `pool.vmImage` in pipeline-, stage-, and job-level pools | `azure-pipelines.yml` | Yes, for a literal image label covered by a reviewed Azure hosted-image rule. |
| `resource_class`, non-image pool names, and image-looking values in unrelated keys | All listed files | No. |

A CircleCI job that delegates to an orb executor does not expose the executor's image in the repository file and is not followed. Local CircleCI declarations elsewhere in the same configuration remain in scope.

A finding is located at the 1-based line of the image value. Parsers return literal declarations as `{ value, line }`; the detector matches only declarations whose value and lifecycle scope are covered by a reviewed rule. An image reference that has no matching, evidence-backed rule is not described as retired.

## Rules and evidence

1. **Azure hosted-image retirement.** A rule may be added only when Microsoft's official hosted-image retirement notice names the affected image and states a deadline. Record the notice URL, `observedAt`, `reviewedAt`, severity, deadline, and the replacement label recommended by that notice. Do not turn an image/software removal or a newer hosted image's availability into a retired-runner-image rule.
2. **CircleCI image deprecation.** A rule may be added only when an official CircleCI deprecation notice identifies the exact image and gives its end-of-life date and replacement guidance. Record that notice URL, `observedAt`, `reviewedAt`, severity, deadline, and replacement. A policy page that only describes a general process does not establish an individual image rule.
3. **Software inside an image.** No new rule is written for GitLab CI or CircleCI. The reviewed runtime and base image rules the container detector uses apply. A tag that names no release line, and an image no rule covers, stay unclassified and are never reported as healthy.

If an official source does not state a readable date or replacement, do not add the rule; state the evidence gap in that issue's pull request. A rule's event and severity must match the date's actual status. An announced deadline in the future is **not** an end-of-life finding: following [decision 0010](0010-scheduled-end-of-life.md), represent it as `scheduled-end-of-life` at low severity, with the announced deadline. When the deadline has passed, a reviewed registry change may promote that same rule identity to the appropriate elapsed lifecycle event and severity. Scans do not compare deadlines with the current clock.

## Registry mapping

Each rule names one image family with a version-less `pkg:generic/azure-pipelines/<family>-image` PURL and an `intdot` VERS range built from the numeric part of the image label. Examples: `ubuntu-22.04` maps to `pkg:generic/azure-pipelines/ubuntu-image` and `vers:intdot/22.04`; `macos-14` maps to `pkg:generic/azure-pipelines/macos-image` and `vers:intdot/14`; `windows-2019` maps to `pkg:generic/azure-pipelines/windows-image` and `vers:intdot/2019`. A range (`vers:intdot/<X` or `>=X|<Y`) is used only when the notice retires a whole series. CircleCI labels whose numeric part is ambiguous under intdot (for example `ubuntu-2004:202201-01`, read as `2004`) get a rule only when the notice retires the whole series; a notice naming one dated tag is recorded as an evidence gap, not a rule. The detector (#501) applies the same label-to-PURL/VERS normalization.

## What is dynamic, and what happens to it

A value is dynamic or cannot be classified safely when interpreting it would require evaluating CI configuration or resolving an external reference. Examples include GitLab variables such as `$IMAGE` and `${IMAGE}`, CircleCI parameters such as `<< parameters.image >>`, `<< pipeline.parameters.image >>`, or `<< .Environment.IMAGE >>`, Azure variables such as `$(vmImage)`, template expressions such as `${{ ... }}`, and values selected by runtime conditions or templates. These values produce no lifecycle finding and are listed as unclassified with their file and line when the parser can locate them.

`latest`, `*-latest`, and other floating aliases do not identify a lifecycle-specific image label and are returned as unclassified, never judged. Unresolved YAML aliases/anchors, merge-key expansion, non-string values, unsupported YAML shapes, and malformed YAML produce no finding; a reference is unclassified when it can be represented accurately without resolving it. Comments and image-like text in unrelated keys are ignored. Offing never evaluates YAML, expands variables, follows templates, resolves orbs, executes CI tools, or makes network requests during parsing or scans.

Each parser is pure and bounded: it receives file contents, accepts at most 1 MiB, uses the existing `yaml` dependency, and returns declarations with 1-based lines or no declarations for malformed/unsupported input. It performs no file or network I/O. The detector reads repository files and bundled, reviewed registry data only.

## Where facts come from

Allowed rule evidence is an official Azure Pipelines hosted-image retirement/deprecation notice, or an official CircleCI image-specific deprecation announcement. The source must state the affected image and deadline; the replacement must be stated by that source. The general Azure hosted-agent image list and general CircleCI support policies can clarify terms and scope, but do not alone establish an individual rule. No GitLab image retirement rules are allowed.

Rejected evidence includes popularity, an image's age, a newer image's existence, inferred support from naming, general recommendations without an affected image and date, third-party lists, and CI failures that do not independently establish an official lifecycle statement.

## Examples for the fixture task

Positive parser cases and intended classification:

- A GitLab job-level `image:` string and a `services:` string (or service object's literal image/name) are parsed at their value lines and judged with the container image rules.
- A CircleCI local `docker.image` is judged the same way; a `machine.image` is reported only when a reviewed CircleCI rule covers it.
- A CircleCI orb reference such as `circleci/node@5.1.0` is unclassified only. It is not judged as an image and its remote contents are not inspected.
- An Azure `pool.vmImage` matching a reviewed, dated hosted-image rule is reported at that value's line.

Must not produce findings:

- Image-looking text in comments or unrelated keys.
- Dynamic variables, parameters, templates, or runtime-selected values.
- `latest`, `ubuntu-latest`, or equivalent floating aliases.
- A CircleCI job that refers only to an orb executor; no image declaration is visible locally.
- An unresolved YAML anchor/alias, malformed file, unsupported shape, or a literal image with no matching reviewed rule.
- A floating tag, or an image no rule covers, however old it looks.

Fixtures include positive declaration examples for each file family, these lookalike and dynamic negatives, at least one zero-finding configuration, and malformed YAML. They document expected values, exact 1-based lines, and why each case is judged, unclassified, or ignored.

## Out of scope for the first version

GitLab-specific lifecycle rules; resolving CircleCI orb contents or orb lifecycle; Azure classic pipeline UI settings and non-YAML pipelines; container images declared outside the listed CI configuration fields; CI variables, template evaluation, configuration imports, runtime pool selection, vulnerability scanning, and executing validators or build tools.

GitLab image retirement coverage may be proposed separately only with an official GitLab source that names a retirement status and date. The container detector does not read `.gitlab-ci.yml` or `.circleci/config.yml`, so the `ci-images` detector owns those declarations and no image is reported twice. Any future orb support must remain offline at scan time and use separately reviewed data rather than fetching orb contents.

## Consequences

- A finding on a GitLab CI or CircleCI image carries the container rule's ID and states that it is about the software inside the image.
- CircleCI orb references are visible as unclassified references, but never become lifecycle findings.
- A CircleCI policy or Azure image catalogue is not enough to guess which versions are retired; only explicit, dated lifecycle evidence creates a rule.
- Future-dated retirements are low-severity scheduled findings until the date passes and a reviewed data update promotes the rule; scan output remains deterministic for a fixed bundle.
- The detector starts at `experimental` with `stable: false`, as required by [decision 0013](0013-detector-maturity.md). It is not Beta or Supported. Promotion requires the independent corpus evidence defined there.
- Fixtures and each parser are separate issues, followed by curated rules, importer, detector wiring, migration guidance, and docs. The detector skeleton must be generated with the repository's `new-detector` command, not copied by hand.
