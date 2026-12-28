import { isMap, isScalar, LineCounter, parseDocument } from "yaml";
import type { YAMLMap } from "yaml";

import { ruleFinding } from "../rule-finding.js";
import type { DetectorFinding, DetectorUnclassifiedReference } from "../sdk.js";
import { imageLifecycle, lifecycleMatches, rulesFor } from "./container/image-lifecycle.js";
import type { ImageRules } from "./container/image-lifecycle.js";
import { parseImageReference } from "./container/parse-image.js";
import { expandMatrix, matrixNote, resolveInput } from "./github-actions-matrix.js";
import type { ResolvedInput } from "./github-actions-matrix.js";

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
    return jobImageNodes(job).flatMap((node) =>
      isScalar(node) && typeof node.value === "string" ? resolveInput(scope, node) : [],
    );
  });
}

/** Judges the `container:` and `services:` images of a workflow's jobs with the container image rules. */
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
    const image = parseImageReference(value);
    if (!image) continue;
    const lifecycle = imageLifecycle(image, rules);
    for (const { rule } of lifecycleMatches(lifecycle)) {
      findings.push(ruleFinding(rule, path, line, `${path} uses ${value}${matrixNote(combinations)}. ${rule.summary}`));
    }
    if (lifecycle.reason && rulesFor(image, rules)) {
      unclassified.push({
        component: image.repository,
        reference: value,
        reason: `${lifecycle.reason}${matrixNote(combinations)}`,
        location: { path, line },
      });
    }
  }
}
