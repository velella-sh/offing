import { isMap, isScalar, LineCounter, parseDocument } from "yaml";
import type { YAMLMap } from "yaml";

import { ruleFinding } from "../rule-finding.js";
import type { DetectorFinding, DetectorUnclassifiedReference } from "../sdk.js";
import { imageLifecycle, lifecycleMatches, rulesFor } from "./container/image-lifecycle.js";
import type { ImageRules } from "./container/image-lifecycle.js";
import { parseImageReference } from "./container/parse-image.js";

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

function declaredImages(contents: string): Array<{ value: string; line: number }> {
  const lines = new LineCounter();
  const document = parseDocument(contents, { lineCounter: lines, prettyErrors: false });
  if (document.errors.length > 0 || !isMap(document.contents)) return [];
  const jobs = document.contents.get("jobs", true);
  if (!isMap(jobs)) return [];
  return jobs.items
    .flatMap(({ value }) => (isMap(value) ? jobImageNodes(value) : []))
    .flatMap((node) =>
      isScalar(node) && typeof node.value === "string" && node.range
        ? [{ value: node.value, line: lines.linePos(node.range[0]).line }]
        : [],
    );
}

/** Judges the `container:` and `services:` images of a workflow's jobs with the container image rules. */
export function judgeJobImages(
  contents: string,
  path: string,
  rules: ImageRules,
  findings: DetectorFinding[],
  unclassified: DetectorUnclassifiedReference[],
): void {
  for (const { value, line } of declaredImages(contents)) {
    const image = parseImageReference(value);
    if (!image) continue;
    const lifecycle = imageLifecycle(image, rules);
    for (const { rule } of lifecycleMatches(lifecycle)) {
      findings.push(ruleFinding(rule, path, line, `${path} uses ${value}. ${rule.summary}`));
    }
    if (lifecycle.reason && rulesFor(image, rules)) {
      unclassified.push({
        component: image.repository,
        reference: value,
        reason: lifecycle.reason,
        location: { path, line },
      });
    }
  }
}
