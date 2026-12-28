// Resolve the requested release without installing it. Only npm ci may install the verified lock.
import { execFileSync } from "node:child_process";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { pathToFileURL } from "node:url";

interface LockedPackage {
  version?: string;
  integrity?: string;
  inBundle?: boolean;
}

export function verifyRelease(packages: Record<string, LockedPackage>, version: string, integrity: string): void {
  const release = packages["node_modules/@velella/offing"];
  if (release?.version !== version || release.integrity !== integrity) {
    throw new Error("Offing does not match the requested npm release");
  }
  for (const [path, entry] of Object.entries(packages)) {
    // Bundled dependencies are inside the parent tarball and share its integrity.
    if (path === "" || entry.inBundle) continue;
    if (!entry.integrity?.startsWith("sha512-")) throw new Error(`Missing SHA-512 integrity for ${path}`);
  }
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  const [version, directory, ebbVersion] = process.argv.slice(2);
  if (!version || !/^\d+\.\d+\.\d+(?:-[0-9A-Za-z]+(?:[.-][0-9A-Za-z]+)*)?$/.test(version) || !directory) {
    throw new Error("Expected an exact Offing version and a temporary installation directory");
  }
  mkdirSync(directory, { recursive: true });
  // A newer Ebb can appear mid-release; a comparison with the CI build must use the data that build used.
  const overrides = ebbVersion ? { overrides: { "@velella/ebb": ebbVersion } } : {};
  const manifest = { private: true, dependencies: { "@velella/offing": version }, ...overrides };
  writeFileSync(join(directory, "package.json"), JSON.stringify(manifest), { flag: "wx" });
  const npm = (...args: string[]) =>
    execFileSync("npm", [...args, "--registry=https://registry.npmjs.org", "--ignore-scripts", "--no-audit", "--no-fund"], {
      cwd: directory,
      encoding: "utf8",
    });
  const integrity = npm("view", `@velella/offing@${version}`, "dist.integrity").trim();
  npm("install", "--package-lock-only");
  const lock = JSON.parse(readFileSync(join(directory, "package-lock.json"), "utf8")) as {
    packages: Record<string, LockedPackage>;
  };
  verifyRelease(lock.packages, version, integrity);
  npm("ci");
}
