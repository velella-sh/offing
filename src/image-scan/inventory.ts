import type { ImageComponent } from "../domain.js";
import { parseOsReleaseDocument } from "../inventory/os-release.js";

export type Observation = Omit<ImageComponent, "status">;

const OS_RELEASE = ["etc/os-release", "usr/lib/os-release"];
const DPKG_STATUS = "var/lib/dpkg/status";
const APK_INSTALLED = ["lib/apk/db/installed", "var/lib/apk/db/installed"];
const PACKAGE_JSON = /(?:^|\/)node_modules\/(?:@[^/]+\/)?[^/]+\/package\.json$/;
const DIST_INFO = /(?:^|\/)(?:site|dist)-packages\/[^/]+\.dist-info\/METADATA$/;

export function object(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

export function evidenceFile(path: string): boolean {
  return (
    OS_RELEASE.includes(path) ||
    path === DPKG_STATUS ||
    APK_INSTALLED.includes(path) ||
    PACKAGE_JSON.test(path) ||
    DIST_INFO.test(path)
  );
}

function field(text: string, prefix: string): string | undefined {
  return text
    .split(/\r?\n/)
    .find((line) => line.startsWith(prefix))
    ?.slice(prefix.length)
    .trim();
}

function observation(kind: Observation["kind"], purl: string, version: unknown, path: string, line = 1): Observation[] {
  if (typeof version !== "string" || !/^[A-Za-z0-9][A-Za-z0-9.+_:!~-]{0,127}$/.test(version)) return [];
  return [{ kind, purl, version, location: { path, line } }];
}

function operatingSystem(files: Map<string, string>): Observation[] {
  const path = OS_RELEASE.find((name) => files.has(name));
  if (!path) return [];
  const release = parseOsReleaseDocument(files.get(path) ?? "")[0];
  const id = release?.values.get("ID")?.value.toLowerCase();
  const version = release?.values.get("VERSION_ID");
  if (!id || !/^[a-z0-9][a-z0-9._-]*$/.test(id) || !version) return [];
  return observation("os", `pkg:generic/${id}`, version.value, path, version.line);
}

const RUNTIMES = [
  { env: "NODE_VERSION", purl: "nodejs", binary: "usr/local/bin/node" },
  { env: "PYTHON_VERSION", purl: "python", binary: /^usr\/local\/bin\/python[0-9.]+$/ },
  { env: "GOLANG_VERSION", purl: "go", binary: "usr/local/go/bin/go" },
] as const;

function runtimes(config: Record<string, unknown>, files: Map<string, string>): Observation[] {
  if (!object(config.config) || !Array.isArray(config.config.Env)) return [];
  const env = new Map<string, { value: string; index: number }>();
  config.config.Env.forEach((value: unknown, index: number) => {
    if (typeof value !== "string") return;
    const split = value.indexOf("=");
    if (split !== -1) env.set(value.slice(0, split), { value: value.slice(split + 1), index });
  });
  return RUNTIMES.flatMap(({ env: key, purl, binary }) => {
    const variable = env.get(key);
    const present =
      typeof binary === "string" ? files.has(binary) : [...files.keys()].some((file) => binary.test(file));
    if (!variable || !present) return [];
    return observation("runtime", `pkg:generic/${purl}`, variable.value, "image-config.json").map((item) => ({
      ...item,
      location: { path: "image-config.json", jsonPointer: `/config/Env/${variable.index}` },
    }));
  });
}

function npmPackage(path: string, contents: string): Observation[] {
  try {
    const value: unknown = JSON.parse(contents);
    if (!object(value) || typeof value.name !== "string" || !/^(?:@[a-z0-9._-]+\/)?[a-z0-9._-]+$/i.test(value.name)) {
      return [];
    }
    return observation("package", `pkg:npm/${value.name.replace(/^@/, "%40")}`, value.version, path).map((item) => ({
      ...item,
      location: { path, jsonPointer: "/version" },
    }));
  } catch {
    return [];
  }
}

function pythonPackage(path: string, contents: string): Observation[] {
  const headers = contents.split(/\r?\n\r?\n/, 1)[0] ?? "";
  const name = field(headers, "Name:");
  if (!name || !/^[a-z0-9_.-]+$/i.test(name)) return [];
  const line = headers.split(/\r?\n/).findIndex((record) => record.startsWith("Version:")) + 1;
  return observation(
    "package",
    `pkg:pypi/${name.toLowerCase().replace(/[-_.]+/g, "-")}`,
    field(headers, "Version:"),
    path,
    line,
  );
}

function nativeRuntime(name: string, version: string, path: string, line: number): Observation[] {
  const purl = name === "nodejs" ? "nodejs" : /^python3(?:\.\d+)?$/.test(name) ? "python" : undefined;
  const upstream = /^(?:\d+:)?(\d+\.\d+\.\d+)(?:$|[-+~.])/.exec(version)?.[1];
  return purl ? observation("runtime", `pkg:generic/${purl}`, upstream, path, line) : [];
}

function nativePackages(path: string, contents: string, dpkg: boolean, distro: string | undefined): Observation[] {
  const result: Observation[] = [];
  let line = 1;
  for (const stanza of contents.split(/\r?\n\r?\n/)) {
    const name = field(stanza, dpkg ? "Package:" : "P:");
    const version = field(stanza, dpkg ? "Version:" : "V:");
    const installed = !dpkg || field(stanza, "Status:")?.endsWith(" ok installed");
    if (installed && version && name && /^[a-z0-9.+_-]+$/i.test(name)) {
      const namespace = distro ? `${distro}/` : "";
      result.push(...observation("package", `pkg:${dpkg ? "deb" : "apk"}/${namespace}${name}`, version, path, line));
      result.push(...nativeRuntime(name, version, path, line));
    }
    line += stanza.split(/\r?\n/).length + 1;
  }
  return result;
}

export function inventory(config: Record<string, unknown>, files: Map<string, string>): Observation[] {
  const os = operatingSystem(files);
  const distro = os[0]?.purl.split("/")[1];
  const result = [...os, ...runtimes(config, files)];
  for (const [path, contents] of files) {
    if (PACKAGE_JSON.test(path)) result.push(...npmPackage(path, contents));
    else if (DIST_INFO.test(path)) result.push(...pythonPackage(path, contents));
    else if (path === DPKG_STATUS || APK_INSTALLED.includes(path)) {
      result.push(...nativePackages(path, contents, path === DPKG_STATUS, distro));
    }
    if (result.length > 50_000) throw new Error("Image inventory exceeds 50,000 components.");
  }
  return result.sort(
    (a, b) =>
      a.purl.localeCompare(b.purl, "en") ||
      a.location.path.localeCompare(b.location.path, "en") ||
      (a.location.line ?? 0) - (b.location.line ?? 0),
  );
}
