// Kubernetes version skew between the control plane a repository states and the node and client versions it states,
// judged by the Ebb skew table. A version that is not written in the repository is never assumed.

import { supports } from "@velella/ebb/compat";

import {
  fact,
  incompatibility,
  type Repository,
  type RepositoryFile,
  type VersionFact,
} from "../compat-check/facts.js";
import { attributeValues, directBlocks, prepareHcl } from "../detectors/terraform/hcl.js";
import { parseManagedKubernetes } from "../detectors/terraform/kubernetes.js";
import type { Incompatibility } from "../domain.js";

const API_SERVER = "pkg:generic/kube-apiserver";
const KUBELET = "pkg:generic/kubelet";

/** The node version attribute of each managed node resource. */
const NODE_ATTRIBUTES: Readonly<Record<string, string>> = {
  aws_eks_node_group: "version",
  azurerm_kubernetes_cluster_node_pool: "orchestrator_version",
  google_container_node_pool: "version",
  google_container_cluster: "node_version",
};

const COMPONENT_IMAGE =
  /\b(?:registry\.k8s\.io|k8s\.gcr\.io)\/(kube-apiserver|kube-controller-manager|kube-scheduler|kube-proxy|kubectl)(?:-(?:amd64|arm64))?:v(\d+\.\d+\.\d+)/g;

/** One line of text, a pattern whose first group is the version, and the component it names. */
const TEXT_PATTERNS: readonly (readonly [RegExp, string])[] = [
  [/\bkindest\/node:v(\d+\.\d+\.\d+)/g, API_SERVER],
  [/^\s*kubernetesVersion:\s*["']?v?(\d+\.\d+\.\d+)/g, API_SERVER],
  [/\bbitnami\/kubectl:(\d+\.\d+(?:\.\d+)?)/g, "pkg:generic/kubectl"],
  [/dl\.k8s\.io\/release\/v(\d+\.\d+\.\d+)\/bin\/[\w/]+\/kubectl\b/g, "pkg:generic/kubectl"],
  [/dl\.k8s\.io\/release\/v(\d+\.\d+\.\d+)\/bin\/[\w/]+\/kubelet\b/g, KUBELET],
];

/** A minor such as `1.29` is completed with `.0`; the skew policy compares minors only. */
function full(version: string): string | undefined {
  const match = /^v?(\d+\.\d+)(\.\d+)?(?:-[\w.]+)?$/.exec(version.trim());
  return match ? `${match[1]}${match[2] ?? ".0"}` : undefined;
}

function textFacts(file: RepositoryFile): VersionFact[] {
  return file.contents.split(/\r?\n/).flatMap((text, index) => {
    if (/^\s*(?:#|\/\/)/.test(text) || text.length > 4096) return [];
    const found: VersionFact[] = [];
    const add = (purl: string, value: string | undefined) => {
      const version = value === undefined ? undefined : full(value);
      if (version !== undefined) found.push(fact(file, purl, version, index + 1));
    };
    for (const match of text.matchAll(COMPONENT_IMAGE)) add(`pkg:generic/${match[1]}`, match[2]);
    for (const [pattern, purl] of TEXT_PATTERNS) for (const match of text.matchAll(pattern)) add(purl, match[1]);
    return found;
  });
}

function terraformFacts(file: RepositoryFile): VersionFact[] {
  const facts: VersionFact[] = [];
  const add = (purl: string, value: string, line: number) => {
    const version = full(value);
    if (version !== undefined) facts.push(fact(file, purl, version, line));
  };
  for (const declaration of parseManagedKubernetes(file.contents)) {
    // A module input of an unknown module may not be a cluster version at all.
    if (declaration.literal && declaration.product) add(API_SERVER, declaration.value, declaration.line);
  }
  const hcl = prepareHcl(file.contents);
  for (const block of hcl ? directBlocks(hcl, 0, hcl.masked.length) : []) {
    const type = /^\s*"([^"\n]+)"/.exec(block.header)?.[1];
    const attribute = block.name === "resource" && type ? NODE_ATTRIBUTES[type] : undefined;
    if (!hcl || attribute === undefined) continue;
    for (const value of attributeValues(hcl, block.bodyStart, block.bodyEnd)) {
      if (value.name === attribute && value.literal) add(KUBELET, value.value, value.line);
    }
  }
  return facts;
}

async function kubernetesFacts(repository: Repository): Promise<VersionFact[]> {
  const files = await repository.read((name) => /\.(?:tf|ya?ml|sh)$|Dockerfile|Containerfile|^Makefile$/i.test(name));
  return files.flatMap((file) => (file.path.endsWith(".tf") ? terraformFacts(file) : textFacts(file)));
}

/**
 * A component is compared with the control plane of its own directory. When that directory states none, it is compared
 * only if the whole repository states one control-plane version, so two clusters are never mixed up.
 */
function controlPlanesFor(component: VersionFact, servers: readonly VersionFact[]): VersionFact[] {
  const own = servers.filter((server) => server.workspace === component.workspace);
  if (own.length > 0) return own;
  return new Set(servers.map((server) => server.version)).size === 1 ? servers.slice(0, 1) : [];
}

export async function evaluateKubernetes(repository: Repository): Promise<Incompatibility[]> {
  const facts = await kubernetesFacts(repository);
  const servers = facts.filter(({ purl }) => purl === API_SERVER);
  const found: Incompatibility[] = [];
  for (const component of facts) {
    if (component.purl === API_SERVER) continue;
    for (const server of controlPlanesFor(component, servers)) {
      const result = supports({
        apiServers: [server.version],
        components: [{ purl: component.purl, version: component.version }],
      });
      const source = result.candidates.find((candidate) => candidate.status === "not-supported")?.source;
      const vers = result.intersections.find((entry) => entry.status === "mismatched")?.vers;
      if (result.status !== "not-supported" || !source || !vers) continue;
      found.push(incompatibility("kubernetes", component, server, vers, source));
    }
  }
  return found;
}
