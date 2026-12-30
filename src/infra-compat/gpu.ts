// CUDA, NVIDIA driver and ML framework compatibility from Dockerfiles and Python manifests, judged by the Ebb GPU
// tables. A driver the repository does not state stays unknown, and so does a combination Ebb does not list.

import { supports } from "@velella/ebb/compat";

import {
  fact,
  incompatibility,
  nearest,
  versionsOf,
  type Repository,
  type RepositoryFile,
  type VersionFact,
} from "../compat-check/facts.js";
import { parseImageReference } from "../detectors/container/parse-image.js";
import { parseDockerfile } from "../detectors/container/parse-dockerfile.js";
import type { Incompatibility } from "../domain.js";

const CUDA = "pkg:generic/nvidia/cuda";
const DRIVER = "pkg:generic/nvidia/driver";
const FRAMEWORK = /^pkg:pypi\/(?:torch|tensorflow(?:-gpu)?)$/;

function imageFacts(file: RepositoryFile, value: string, line: number): VersionFact[] {
  const image = parseImageReference(value);
  const tag = image?.tag;
  if (!image || !tag) return [];
  if (image.repository === "nvidia/cuda") {
    const cuda = /^\d+\.\d+/.exec(tag)?.[0];
    return cuda ? [fact(file, CUDA, cuda, line, { line: true })] : [];
  }
  if (image.repository === "pytorch/pytorch") {
    const match = /^(\d+\.\d+\.\d+)-cuda(\d+\.\d+)/.exec(tag);
    if (!match?.[1] || !match[2]) return [];
    const build = `cu${match[2].replace(".", "")}`;
    return [fact(file, "pkg:pypi/torch", match[1], line, { build }), fact(file, CUDA, match[2], line, { line: true })];
  }
  const tensorflow = image.repository === "tensorflow/tensorflow" ? /^(\d+\.\d+\.\d+)-gpu/.exec(tag)?.[1] : undefined;
  return tensorflow ? [fact(file, "pkg:pypi/tensorflow", tensorflow, line)] : [];
}

function dockerfileFacts(file: RepositoryFile): VersionFact[] {
  const images = parseDockerfile(file.contents).flatMap((declaration) =>
    declaration.kind === "image" ? imageFacts(file, declaration.value, declaration.line) : [],
  );
  const installed = file.contents.split(/\r?\n/).flatMap((text, index) => {
    if (/^\s*#/.test(text)) return [];
    const driver = /\bnvidia-(?:driver|headless)-(\d{3})\b/.exec(text)?.[1];
    const cuda = /^\s*(?:ENV|ARG)\s+CUDA_VERSION[= ]["']?(\d+\.\d+)/i.exec(text)?.[1];
    return [
      ...(driver ? [fact(file, DRIVER, driver, index + 1, { line: true })] : []),
      ...(cuda ? [fact(file, CUDA, cuda, index + 1, { line: true })] : []),
    ];
  });
  return [...images, ...installed];
}

/** A framework release against one stated CUDA runtime or driver. */
function frameworkResults(framework: VersionFact, other: VersionFact) {
  return versionsOf(other).map((version) =>
    supports({
      subject: `pkg:pypi/${framework.purl.replace("pkg:pypi/", "")}`,
      version: framework.version,
      os: "linux",
      ...(framework.build === undefined ? {} : { build: framework.build }),
      ...(other.purl === DRIVER ? { driver: version } : { cuda: version.split(".").slice(0, 2).join(".") }),
    }),
  );
}

function frameworkPair(framework: VersionFact, other: VersionFact): Incompatibility | undefined {
  const results = frameworkResults(framework, other);
  const [first] = results;
  const source = first?.evidence[0]?.source;
  if (!source || results.some((result) => result.status !== "not-supported")) return undefined;
  return incompatibility("gpu", framework, other, first.reason, source);
}

/** Minor-version compatibility is the lowest driver floor NVIDIA documents for a CUDA release. */
function cudaPair(cuda: VersionFact, driver: VersionFact): Incompatibility | undefined {
  let row;
  for (const version of versionsOf(cuda)) {
    for (const driverVersion of versionsOf(driver)) {
      const result = supports(CUDA, version, DRIVER, driverVersion, {
        scope: "linux-minor",
      });
      if (result.status !== "not-supported") return undefined;
      row = result.row;
    }
  }
  const vers = row?.requires.find((requirement) => requirement.purl === DRIVER)?.vers;
  return row && vers !== undefined ? incompatibility("gpu", cuda, driver, vers, row.source) : undefined;
}

export async function evaluateGpu(
  repository: Repository,
  versionFacts: readonly VersionFact[],
): Promise<Incompatibility[]> {
  const dockerfiles = await repository.read((name) => /Dockerfile|Containerfile/i.test(name));
  const facts = [...versionFacts, ...dockerfiles.flatMap(dockerfileFacts)];
  const cudas = facts.filter(({ purl }) => purl === CUDA);
  const drivers = facts.filter(({ purl }) => purl === DRIVER);
  const found: (Incompatibility | undefined)[] = [];
  for (const framework of facts.filter(({ purl }) => FRAMEWORK.test(purl))) {
    // A wheel built for one CUDA release ships its own runtime, so a toolkit in the image does not apply to it.
    const toolkits = framework.build === undefined ? nearest(framework, cudas) : [];
    for (const other of [...toolkits, ...nearest(framework, drivers)]) found.push(frameworkPair(framework, other));
  }
  for (const cuda of cudas) for (const driver of nearest(cuda, drivers)) found.push(cudaPair(cuda, driver));
  return found.filter((entry) => entry !== undefined);
}
