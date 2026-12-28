/**
 * Pure, bounded parsers for the YAML CI systems: Bitbucket Pipelines, Travis CI, Buildkite, Woodpecker, Drone and
 * Cloud Build. Aliases, merge keys, non-string values and malformed files are ignored rather than evaluated.
 */
import { LineCounter, isMap, isScalar, isSeq, parseAllDocuments } from "yaml";
import { MAXIMUM_INPUT_BYTES, classifyReferences } from "./reference.js";
import type { CiParseResult, CiReference } from "./reference.js";

type Add = (node: unknown, runtime?: string) => void;

function parseWith(contents: string, collect: (root: unknown, add: Add) => void): CiParseResult {
  const empty: CiParseResult = { declarations: [], unclassified: [] };
  if (Buffer.byteLength(contents, "utf8") > MAXIMUM_INPUT_BYTES) return empty;
  try {
    const lineCounter = new LineCounter();
    const parsed = parseAllDocuments(contents, { lineCounter, merge: false });
    const documents = Array.isArray(parsed) ? parsed : [];
    if (documents.some((document) => document.errors.length > 0)) return empty;
    const references: CiReference[] = [];
    const add: Add = (node, runtime) => {
      if (!isScalar(node) || !node.range) return;
      // The source text keeps `3.10` from reading as the number 3.1.
      const value = typeof node.value === "number" ? node.source : node.value;
      if (typeof value !== "string") return;
      const line = lineCounter.linePos(node.range[0]).line;
      references.push(runtime ? runtimeReference(runtime, value, line) : { value, line });
    };
    for (const document of documents) collect(document.contents, add);
    return classifyReferences(references);
  } catch {
    return empty;
  }
}

/** A Travis version key as the official image of that runtime: `go: 1.20.x` is `golang:1.20`. */
function runtimeReference(runtime: string, version: string, line: number): CiReference {
  const floating = /^(?:node|stable|lts\/\*|latest|nightly|tip|master)$/.test(version);
  const tag = floating ? "latest" : version.replace(/^ruby-|(?:\.x)+$/g, "");
  return { value: `${runtime} ${version}`, line, image: `${runtime}:${tag}` };
}

function child(node: unknown, key: string): unknown {
  return isMap(node) ? node.get(key, true) : undefined;
}

/** The entries of a list, or the values of a named map. */
function entries(node: unknown): unknown[] {
  if (isSeq(node)) return node.items;
  return isMap(node) ? node.items.map((item) => item.value) : [];
}

/** `image: x` or `image: { name: x }`, at any depth. */
function everyImage(node: unknown, add: Add): void {
  if (isSeq(node)) for (const item of node.items) everyImage(item, add);
  if (!isMap(node)) return;
  for (const { key, value } of node.items) {
    if (isScalar(key) && key.value === "image") add(isMap(value) ? value.get("name", true) : value);
    else everyImage(value, add);
  }
}

export function parseBitbucketPipelines(contents: string): CiParseResult {
  return parseWith(contents, (root, add) => {
    const image = child(root, "image");
    add(isMap(image) ? child(image, "name") : image);
    everyImage(child(root, "definitions"), add);
    everyImage(child(root, "pipelines"), add);
  });
}

/** Woodpecker and Drone share one shape: named or listed containers, each with an `image`. */
export function parseContainerSteps(contents: string): CiParseResult {
  return parseWith(contents, (root, add) => {
    for (const key of ["clone", "steps", "pipeline", "services"]) {
      for (const step of entries(child(root, key))) add(child(step, "image"));
    }
  });
}

const DOCKER_PLUGIN = /(?:^|\/)docker(?:-buildkite-plugin)?(?:\.git)?(?:#|$)/;

function dockerPlugin(node: unknown, add: Add): void {
  if (!isMap(node)) return;
  for (const { key, value } of node.items) {
    if (isScalar(key) && DOCKER_PLUGIN.test(String(key.value))) add(child(value, "image"));
  }
}

function buildkiteSteps(node: unknown, add: Add): void {
  for (const step of entries(node)) {
    add(child(step, "image"));
    const plugins = child(step, "plugins");
    if (isSeq(plugins)) for (const plugin of plugins.items) dockerPlugin(plugin, add);
    else dockerPlugin(plugins, add);
    buildkiteSteps(child(step, "steps"), add);
  }
}

export function parseBuildkite(contents: string): CiParseResult {
  return parseWith(contents, (root, add) => {
    add(child(root, "image"));
    buildkiteSteps(isSeq(root) ? root : child(root, "steps"), add);
  });
}

export function parseCloudBuild(contents: string): CiParseResult {
  return parseWith(contents, (root, add) => {
    for (const step of entries(child(root, "steps"))) add(child(step, "name"));
  });
}

const TRAVIS_RUNTIMES = {
  node_js: "node",
  python: "python",
  rvm: "ruby",
  php: "php",
  go: "golang",
  jdk: "jdk",
  dist: "ubuntu",
};

function travisVersions(job: unknown, add: Add): void {
  for (const [key, runtime] of Object.entries(TRAVIS_RUNTIMES)) {
    const node = child(job, key);
    for (const item of isSeq(node) ? node.items : [node]) add(item, runtime);
  }
}

export function parseTravis(contents: string): CiParseResult {
  return parseWith(contents, (root, add) => {
    travisVersions(root, add);
    for (const key of ["jobs", "matrix"]) {
      for (const job of entries(child(child(root, key), "include"))) travisVersions(job, add);
    }
  });
}
