import { isMap, isScalar, isSeq, LineCounter, parseDocument } from "yaml";
import type { YAMLMap } from "yaml";

import { ruleFinding } from "../rule-finding.js";
import type { DetectorFinding, DetectorUnclassifiedReference } from "../sdk.js";
import { imageLifecycle, lifecycleMatches, rulesFor } from "./container/image-lifecycle.js";
import type { ImageRules } from "./container/image-lifecycle.js";
import { parseImageReference } from "./container/parse-image.js";
import { expandMatrix, matrixNote, resolveInput } from "./github-actions-matrix.js";
import type { ResolvedInput } from "./github-actions-matrix.js";

const DOCKER_USES = "docker://";

/** The `uses: docker://image` of each step of a job. A `uses` value takes no expression. */
function stepImages(job: YAMLMap, lines: LineCounter): ResolvedInput[] {
  const steps = job.get("steps", true);
  if (!isSeq(steps)) return [];
  return steps.items.flatMap((step) => {
    const node = isMap(step) ? step.get("uses", true) : undefined;
    if (!isScalar(node) || typeof node.value !== "string" || !node.value.startsWith(DOCKER_USES) || !node.range)
      return [];
    const value = node.value.slice(DOCKER_USES.length);
    return [{ value, line: lines.linePos(node.range[0]).line, expression: false }];
  });
}

/** The `image` of a service or of a job container, which may also be written as a bare string. */
function imageNode(value: unknown): unknown {
  return isMap(value) ? value.get("image", true) : value;
}

function jobImageNodes(job: YAMLMap): unknown[] {
  const services = job.get("services", true);
  return [
    imageNode(job.get("container", true)),
    ...(isMap(services) ? services.items.map(({ value }) => imageNode(value)) : []),
  ];
}

function declaredImages(contents: string): ResolvedInput[] {
  const lines = new LineCounter();
  const document = parseDocument(contents, {
    lineCounter: lines,
    prettyErrors: false,
  });
  if (document.errors.length > 0 || !isMap(document.contents)) return [];
  const jobs = document.contents.get("jobs", true);
  if (!isMap(jobs)) return [];
  return jobs.items.flatMap(({ value: job }) => {
    if (!isMap(job)) return [];
    // GitHub does not offer the `env` context to `container` or `services`.
    const scope = {
      document,
      lines,
      matrix: expandMatrix(document, job),
      env: [],
    };
    return [
      ...jobImageNodes(job).flatMap((node) =>
        isScalar(node) && typeof node.value === "string" ? resolveInput(scope, node) : [],
      ),
      ...stepImages(job, lines),
    ];
  });
}

/** Judges one literal image with the container image rules. A dynamic or invalid value is skipped. */
export function judgeImage(
  value: string,
  line: number,
  path: string,
  rules: ImageRules,
  findings: DetectorFinding[],
  unclassified: DetectorUnclassifiedReference[],
  note = "",
): void {
  const image = parseImageReference(value);
  if (!image) return;
  const lifecycle = imageLifecycle(image, rules);
  for (const { rule } of lifecycleMatches(lifecycle)) {
    findings.push(ruleFinding(rule, path, line, `${path} uses ${value}${note}. ${rule.summary}`));
  }
  if (lifecycle.reason && rulesFor(image, rules)) {
    unclassified.push({
      component: image.repository,
      reference: value,
      reason: `${lifecycle.reason}${note}`,
      location: { path, line },
    });
  }
}

/** Judges the `container:`, `services:` and `uses: docker://` images of a workflow's jobs. */
export function judgeJobImages(
  contents: string,
  path: string,
  rules: ImageRules,
  findings: DetectorFinding[],
  unclassified: DetectorUnclassifiedReference[],
): void {
  for (const { value, line, expression, combinations } of declaredImages(contents)) {
    if (expression) {
      unclassified.push({
        component: "container image",
        reference: value,
        reason: `the image is an expression, which Offing does not evaluate${matrixNote(combinations)}`,
        location: { path, line },
      });
      continue;
    }
    judgeImage(value, line, path, rules, findings, unclassified, matrixNote(combinations));
  }
}
