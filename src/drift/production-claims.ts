/**
 * What a repository says it deploys under a given name: Lambda runtimes in Terraform and SAM/CloudFormation, EKS
 * cluster versions in Terraform, and container images in Kubernetes manifests. Only literal values are claims.
 * Files are parsed, never evaluated or executed.
 */
import { readFile, readdir, stat } from "node:fs/promises";
import { join } from "node:path";

import { isMap, parseAllDocuments, parseDocument } from "yaml";

import { parseImageReference } from "../detectors/container/parse-image.js";
import { namedFunctions } from "../detectors/serverless/parse-template.js";
import { attributeValues, directBlocks, prepareHcl } from "../detectors/terraform/hcl.js";
import type { HclAttributeValue, HclBlock, HclSource } from "../detectors/terraform/hcl.js";
import { k8sWorkloadsImporter } from "../inventory/k8s-workloads.js";
import { relativePosix } from "../paths.js";
import { ignoredDirectories, maximumFileBytes } from "../source-files.js";

interface Evidence {
  path: string;
  line: number;
  source: string;
}

export interface Claim {
  /** A Lambda function name, an EKS cluster name, or `<namespace>/<kind>/<name>` for a workload. */
  name: string;
  /** `lambda`, `eks`, or the Docker Hub repository of an image. */
  subject: string;
  /** The value as written; absent when the repository states it in a form Offing does not resolve. */
  value?: string;
  evidence: Evidence;
}

const MAXIMUM_FILES = 5000;
const SKIPPED = new Set([...ignoredDirectories, "vendor", "fixtures", "__fixtures__", "testdata", ".terraform"]);

async function files(directory: string, found: string[] = []): Promise<string[]> {
  const entries = await readdir(directory, { withFileTypes: true }).catch(() => []);
  for (const entry of entries.sort((a, b) => a.name.localeCompare(b.name))) {
    if (found.length >= MAXIMUM_FILES) break;
    const path = join(directory, entry.name);
    if (entry.isDirectory() && !SKIPPED.has(entry.name)) await files(path, found);
    else if (entry.isFile() && /\.(?:tf|ya?ml)$/.test(entry.name)) found.push(path);
  }
  return found;
}

function literalOf(attributes: readonly HclAttributeValue[], name: string): string | undefined {
  const found = attributes.find((attribute) => attribute.name === name);
  return found?.literal ? found.value : undefined;
}

interface TerraformShape {
  subject: "lambda" | "eks";
  names: readonly string[];
  versions: readonly string[];
}

function terraformShape(block: HclBlock, attributes: readonly HclAttributeValue[]): TerraformShape | undefined {
  const type = /^\s*"([^"\n]+)"/.exec(block.header)?.[1];
  if (block.name === "resource" && type === "aws_lambda_function")
    return { subject: "lambda", names: ["function_name"], versions: ["runtime"] };
  if (block.name === "resource" && type === "aws_eks_cluster")
    return { subject: "eks", names: ["name"], versions: ["version"] };
  if (block.name === "module" && literalOf(attributes, "source")?.includes("terraform-aws-modules/eks/aws"))
    return { subject: "eks", names: ["cluster_name", "name"], versions: ["cluster_version", "kubernetes_version"] };
  return undefined;
}

function terraformClaim(hcl: HclSource, block: HclBlock, path: string): Claim | undefined {
  const attributes = attributeValues(hcl, block.bodyStart, block.bodyEnd);
  const shape = terraformShape(block, attributes);
  if (!shape) return undefined;
  const name = shape.names.map((key) => literalOf(attributes, key)).find((value) => value !== undefined);
  const version = attributes.find((attribute) => shape.versions.includes(attribute.name));
  if (name === undefined || version === undefined) return undefined;
  return {
    name,
    subject: shape.subject,
    ...(version.literal ? { value: version.value } : {}),
    evidence: { path, line: version.line, source: `Terraform ${version.name}` },
  };
}

function terraformClaims(contents: string, path: string): Claim[] {
  const hcl = prepareHcl(contents);
  if (!hcl) return [];
  return directBlocks(hcl, 0, hcl.masked.length).flatMap((block) => terraformClaim(hcl, block, path) ?? []);
}

const isRecord = (value: unknown): value is Record<string, unknown> => typeof value === "object" && value !== null;

const field = (value: unknown, key: string): unknown => (isRecord(value) ? value[key] : undefined);

/** Image names a kustomization rewrites, so the tag written in a base manifest is not what gets deployed. */
function overriddenImages(contents: string): string[] {
  const document = parseDocument(contents, { merge: false });
  if (document.errors.length > 0 || !isMap(document.contents)) return [];
  const images = field(document.toJS({ maxAliasCount: 0 }), "images");
  if (!Array.isArray(images)) return [];
  return images.flatMap((image: unknown) => {
    const name = field(image, "name");
    return typeof name === "string" ? (parseImageReference(name)?.repository ?? []) : [];
  });
}

/** The value an RFC 6901 pointer names inside `document`. */
export function valueAt(document: unknown, pointer: string): unknown {
  return pointer
    .split("/")
    .slice(1)
    .map((part) => part.replaceAll("~1", "/").replaceAll("~0", "~"))
    .reduce<unknown>(field, document);
}

/** The tag of the image reference at `pointer`, as written. */
export function imageTag(document: unknown, pointer: string): string | undefined {
  const reference = valueAt(document, pointer);
  return typeof reference === "string" ? parseImageReference(reference)?.tag : undefined;
}

/** Repository manifests read through the inventory importer, so both sides name workloads and images alike. */
function manifestClaims(contents: string, path: string): Claim[] {
  const claims: Claim[] = [];
  for (const document of parseAllDocuments(contents, { merge: false })) {
    if (document.errors.length > 0 || !isMap(document.contents)) continue;
    const list = { kind: "List", items: [document.toJS({ maxAliasCount: 0 }) as unknown] };
    if (!k8sWorkloadsImporter.detect(list, path)) continue;
    const line = contents.slice(0, document.contents.range?.[0] ?? 0).split("\n").length;
    for (const item of k8sWorkloadsImporter.items(list, path)) {
      if (!item.purl.startsWith("pkg:docker/")) continue;
      const value = imageTag(list, item.pointer);
      claims.push({
        name: item.resource,
        subject: item.purl.slice("pkg:docker/".length),
        ...(value === undefined ? {} : { value }),
        evidence: { path, line, source: "Kubernetes manifest image" },
      });
    }
  }
  return claims;
}

function claimsIn(contents: string, path: string): Claim[] {
  if (path.endsWith(".tf")) return terraformClaims(contents, path);
  if (/(?:^|\/)template\.ya?ml$/.test(path)) {
    return namedFunctions(contents).map(({ name, runtime, line }) => ({
      name,
      subject: "lambda",
      ...(runtime === undefined ? {} : { value: runtime }),
      evidence: { path, line, source: "CloudFormation Runtime" },
    }));
  }
  return manifestClaims(contents, path);
}

/** Every deployment claim under `root`. A file that does not parse states nothing. */
export async function repositoryClaims(root: string): Promise<Claim[]> {
  const claims: Claim[] = [];
  const overridden = new Set<string>();
  for (const file of await files(root)) {
    if ((await stat(file)).size > maximumFileBytes) continue;
    const contents = await readFile(file, "utf8");
    const path = relativePosix(root, file);
    try {
      if (/(?:^|\/)kustomization\.ya?ml$/.test(path)) {
        for (const image of overriddenImages(contents)) overridden.add(image);
      } else claims.push(...claimsIn(contents, path));
    } catch {
      continue;
    }
  }
  return claims.map((claim) => {
    if (!overridden.has(claim.subject)) return claim;
    return { name: claim.name, subject: claim.subject, evidence: claim.evidence };
  });
}
