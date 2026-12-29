import { readFile, readdir } from "node:fs/promises";
import { basename, join } from "node:path";

import { loadDataFile } from "../../ebb-data.js";
import { withForecastVersion } from "../../forecast-version.js";
import { imageLifecycle, lifecycleMatches, loadImageRules, rulesFor } from "../container/image-lifecycle.js";
import type { ImageRules } from "../container/image-lifecycle.js";
import { parseImageReference } from "../container/parse-image.js";
import type { ImageReference } from "../container/parse-image.js";
import type { UnclassifiedReference } from "../../domain.js";
import { relativePosix } from "../../paths.js";
import { validateRegistryV2 } from "@velella/ebb/registry";
import type { RegistryV2Rule } from "@velella/ebb/registry";
import { DETECTOR_API_VERSION } from "../../sdk.js";
import type { Detector, DetectorAnalysis, DetectorContext, DetectorFinding, DetectorInputs } from "../../sdk.js";
import { versContains } from "@velella/ebb/purl";
import { parseAzurePipelines } from "./parse-azure-pipelines.js";
import { parseCircleci } from "./parse-circleci.js";
import { parseGitlabCi } from "./parse-gitlab-ci.js";
import { parseJenkinsfile } from "./parse-jenkinsfile.js";
import {
  parseBitbucketPipelines,
  parseBuildkite,
  parseCloudBuild,
  parseContainerSteps,
  parseTravis,
} from "./parse-yaml-ci.js";
import { required } from "../../required.js";

/**
 * CI runner image lifecycle detector (decision 0014).
 *
 * Literal images in GitLab CI, CircleCI, Jenkins, Bitbucket Pipelines, Travis CI, Buildkite, Woodpecker, Drone and
 * Cloud Build, and Travis CI runtime versions, are judged with the container detector's image rules: the finding is about the
 * software inside the image, not about the CI service retiring it.
 * Azure `pool.vmImage` labels are normalized to `pkg:generic/azure-pipelines/<family>-image` + an intdot version
 * and matched against the registry. Nothing is fetched and no CI tool is run.
 */

const MAXIMUM_DEPTH = 8;
const MAXIMUM_FILES = 500;
const SKIPPED_DIRECTORIES = new Set([
  ".git",
  "node_modules",
  "bower_components",
  "vendor",
  "dist",
  "build",
  "bin",
  "obj",
  "target",
  ".venv",
  "venv",
  "fixtures",
  "__fixtures__",
  "testdata",
]);

/** The systems whose files state images: how each is named in a finding and read. */
const IMAGE_SYSTEMS = {
  gitlab: { service: "GitLab CI", component: "gitlab-ci-image", parse: parseGitlabCi },
  circleci: { service: "CircleCI", component: "circleci-image", parse: parseCircleci },
  jenkins: { service: "Jenkins", component: "jenkins-image", parse: parseJenkinsfile },
  bitbucket: { service: "Bitbucket Pipelines", component: "bitbucket-pipelines-image", parse: parseBitbucketPipelines },
  travis: { service: "Travis CI", component: "travis-ci-version", parse: parseTravis },
  buildkite: { service: "Buildkite", component: "buildkite-image", parse: parseBuildkite },
  woodpecker: { service: "Woodpecker", component: "woodpecker-image", parse: parseContainerSteps },
  drone: { service: "Drone", component: "drone-image", parse: parseContainerSteps },
  cloudbuild: { service: "Cloud Build", component: "cloud-build-image", parse: parseCloudBuild },
};

type CiImageFileKind = keyof typeof IMAGE_SYSTEMS | "azure";

/** Files read by name, wherever they sit. */
const FILE_NAMES: Readonly<Record<string, CiImageFileKind>> = {
  ".gitlab-ci.yml": "gitlab",
  "azure-pipelines.yml": "azure",
  Jenkinsfile: "jenkins",
  "bitbucket-pipelines.yml": "bitbucket",
  ".travis.yml": "travis",
  ".woodpecker.yml": "woodpecker",
  ".woodpecker.yaml": "woodpecker",
  ".drone.yml": "drone",
  "cloudbuild.yaml": "cloudbuild",
  "cloudbuild.yml": "cloudbuild",
  "cloudbuild.json": "cloudbuild",
};

function fileKind(name: string, directory: string): CiImageFileKind | undefined {
  if (Object.hasOwn(FILE_NAMES, name)) return FILE_NAMES[name];
  const parent = basename(directory);
  if (parent === ".circleci") return name === "config.yml" ? "circleci" : undefined;
  if (!/\.ya?ml$/.test(name)) return undefined;
  if (parent === ".buildkite") return "buildkite";
  return parent === ".woodpecker" ? "woodpecker" : undefined;
}

interface CiImageFile {
  path: string;
  name: CiImageFileKind;
}

async function ciImageFiles(root: string): Promise<CiImageFile[]> {
  const files: CiImageFile[] = [];
  async function walk(directory: string, depth: number): Promise<void> {
    if (depth > MAXIMUM_DEPTH || files.length >= MAXIMUM_FILES) return;
    let entries;
    try {
      entries = await readdir(directory, { withFileTypes: true });
    } catch {
      return;
    }
    for (const entry of entries.sort((left, right) => left.name.localeCompare(right.name))) {
      if (entry.isSymbolicLink()) continue;
      if (entry.isDirectory()) {
        if (!SKIPPED_DIRECTORIES.has(entry.name)) await walk(join(directory, entry.name), depth + 1);
      } else if (entry.isFile()) {
        const name = fileKind(entry.name, directory);
        if (name) files.push({ path: join(directory, entry.name), name });
      }
    }
  }
  await walk(root, 0);
  return files;
}

/** `ubuntu-22.04` → `pkg:generic/azure-pipelines/ubuntu-image` + `22.04`; undefined for labels with no family. */
function azureNormalize(label: string): { purl: string; version: string } | undefined {
  const match = /^(ubuntu|macos|windows)-([\d.]+)$/i.exec(label);
  if (!match) return undefined;
  const [, family, version] = match;
  return {
    purl: `pkg:generic/azure-pipelines/${required(family, "image family").toLowerCase()}-image`,
    version: required(version, "image version"),
  };
}

type Unclassified = Omit<UnclassifiedReference, "detector">;

function unclassifiedFrom(
  component: string,
  path: string,
  items: readonly { value: string; reason: string; line: number }[],
): Unclassified[] {
  return items.map((item) => ({
    component,
    reference: item.value,
    reason: item.reason,
    location: { path, line: item.line },
  }));
}

function ciFinding(rule: RegistryV2Rule, path: string, line: number, summary: string): DetectorFinding {
  return {
    id: `${rule.id}:${path}:${line}`,
    ruleId: rule.id,
    title: rule.title,
    summary,
    severity: rule.severity,
    location: { path, line },
    ...(rule.replacement ? { replacement: rule.replacement } : {}),
    ...(rule.deadline ? { deadline: rule.deadline } : {}),
    ...(rule.migration ? { migration: rule.migration } : {}),
    sources: rule.sources,
  };
}

/** CircleCI convenience images tag the runtime release they hold, so each is judged as its Docker Hub image. */
const CONVENIENCE_IMAGE = /^(?:cimg|circleci)\/(node|python|php|ruby)$/;

function runtimeImage(value: string): ImageReference | undefined {
  const image = parseImageReference(value);
  const runtime = image?.registry === "docker.io" ? CONVENIENCE_IMAGE.exec(image.repository)?.[1] : undefined;
  if (!image || !runtime) return image;
  const tag = image.tag?.replace(/(?:-(?:node|browsers))+$/, "");
  return {
    ...image,
    repository: `library/${runtime}`,
    ...(tag === undefined ? {} : { tag }),
  };
}

/**
 * Judge literal images with the container image rules. An image no rule covers stays unclassified, never healthy.
 * `machine.image` labels name no Docker Hub repository, so they end up unclassified too.
 */
function judgeImages(
  service: string,
  component: string,
  path: string,
  parsed: {
    declarations: readonly { value: string; line: number; image?: string }[];
    unclassified: readonly { value: string; reason: string; line: number }[];
  },
  imageRules: ImageRules,
): DetectorAnalysis {
  const findings = new Map<string, DetectorFinding>();
  const unclassified = [...parsed.unclassified];
  for (const { value, line, image: stated } of parsed.declarations) {
    const image = runtimeImage(stated ?? value);
    if (!image || !rulesFor(image, imageRules)) {
      unclassified.push({
        value,
        line,
        reason: "no lifecycle rule covers this image",
      });
      continue;
    }
    const lifecycle = imageLifecycle(image, imageRules);
    if (lifecycle.reason) unclassified.push({ value, line, reason: lifecycle.reason });
    for (const { rule, version } of lifecycleMatches(lifecycle)) {
      const subject = stated ? "the runtime version" : "the software inside the image";
      const summary = `${path} uses ${value}. This is about ${subject}, not a ${service} retirement. ${rule.summary}`;
      const finding = withForecastVersion(ciFinding(rule, path, line, summary), version);
      findings.set(finding.id, finding);
    }
  }
  unclassified.sort((left, right) => left.line - right.line);
  return {
    findings: [...findings.values()],
    unclassified: unclassifiedFrom(component, path, unclassified),
  };
}

async function analyzeCiFile(
  name: CiImageFileKind,
  path: string,
  contents: string,
  rulesByPurl: ReadonlyMap<string, RegistryV2Rule[]>,
  imageRules: () => Promise<ImageRules>,
): Promise<DetectorAnalysis> {
  if (name !== "azure") {
    const { service, component, parse } = IMAGE_SYSTEMS[name];
    return judgeImages(service, component, path, parse(contents), await imageRules());
  }
  const azure = parseAzurePipelines(contents);
  const findings: DetectorFinding[] = [];
  for (const declaration of azure.declarations) {
    const normalized = azureNormalize(declaration.value);
    if (!normalized) continue;
    for (const rule of rulesByPurl.get(normalized.purl) ?? []) {
      if (versContains(rule.vers, normalized.version)) {
        findings.push(
          ciFinding(rule, path, declaration.line, `${path} uses vmImage ${declaration.value}. ${rule.summary}`),
        );
      }
    }
  }
  return {
    findings,
    unclassified: unclassifiedFrom("azure-pipelines-image", path, azure.unclassified),
  };
}

export class CiImagesDetector implements Detector {
  readonly apiVersion = DETECTOR_API_VERSION;
  readonly id = "ci-images";
  readonly version = "3";
  /** The files `scan` may read; conformance fails a scan that reads another. */
  readonly inputs: DetectorInputs = {
    fileNames: Object.keys(FILE_NAMES),
    directories: [".circleci", ".buildkite", ".woodpecker"],
  };

  constructor(
    private readonly loadRules: () => Promise<RegistryV2Rule[]> = async () =>
      validateRegistryV2(await loadDataFile("registry/ci-images.json")).rules,
  ) {}

  async scan(context: DetectorContext): Promise<DetectorFinding[]> {
    return [...(await this.analyze(context)).findings];
  }

  async analyze(context: DetectorContext): Promise<DetectorAnalysis> {
    const files = await ciImageFiles(context.root);
    if (files.length === 0) return { findings: [], unclassified: [] };

    const rules = await this.loadRules();
    const rulesByPurl = new Map<string, RegistryV2Rule[]>();
    for (const rule of rules) {
      const existing = rulesByPurl.get(rule.purl);
      if (existing) existing.push(rule);
      else rulesByPurl.set(rule.purl, [rule]);
    }

    let loaded: Promise<ImageRules> | undefined;
    const imageRules = (): Promise<ImageRules> => (loaded ??= loadImageRules());
    const findings: DetectorFinding[] = [];
    const unclassified: Omit<UnclassifiedReference, "detector">[] = [];
    for (const file of files) {
      let contents: string;
      try {
        contents = await readFile(file.path, "utf8");
      } catch {
        continue;
      }
      const path = relativePosix(context.root, file.path);
      const result = await analyzeCiFile(file.name, path, contents, rulesByPurl, imageRules);
      findings.push(...result.findings);
      unclassified.push(...result.unclassified);
    }

    findings.sort(
      (left, right) =>
        left.location.path.localeCompare(right.location.path) ||
        (left.location.line ?? 0) - (right.location.line ?? 0) ||
        left.id.localeCompare(right.id),
    );
    return { findings, unclassified };
  }
}

export const ciImagesDetector = new CiImagesDetector();
