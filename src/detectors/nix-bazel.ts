import { readdir, readFile } from "node:fs/promises";
import { join } from "node:path";

import { purlIdentity } from "@velella/ebb/purl";
import { validateRegistryV2, type RegistryV2Rule } from "@velella/ebb/registry";

import { loadDataFile } from "../ebb-data.js";
import { isComponentImpactRule } from "../lifecycle-event.js";
import { relativePosix } from "../paths.js";
import { ruleFinding, sortFindings } from "../rule-finding.js";
import { defineDetector, DETECTOR_API_VERSION } from "../sdk.js";
import type { DetectorContext, DetectorFinding } from "../sdk.js";
import { parseBazelVersion, parseFlakeLock, parseModuleBazel } from "./nix-bazel/parse.js";
import { ruleCovers } from "../verdict.js";

/**
 * Nix and Bazel lifecycle detector.
 *
 * It reports the nixpkgs channel a `flake.lock` pins and the Bazel version that `.bazelversion` or the
 * `bazel_compatibility` of `MODULE.bazel` declares, against the NixOS and Bazel rules in
 * `registry/infrastructure.json`. Nothing is executed and nothing is fetched.
 */

const MAXIMUM_DEPTH = 8;
const MAXIMUM_FILES = 2000;
const SKIPPED_DIRECTORIES = new Set([".git", "node_modules", "vendor", "dist", "build", "fixtures", "testdata"]);

const FILES = {
  "flake.lock": {
    purl: "pkg:generic/nixos",
    parse: parseFlakeLock,
    declares: (value: string) => `pins the nixpkgs ${value} channel`,
  },
  ".bazelversion": {
    purl: "pkg:github/bazelbuild/bazel",
    parse: parseBazelVersion,
    declares: (value: string) => `selects Bazel ${value}`,
  },
  "MODULE.bazel": {
    purl: "pkg:github/bazelbuild/bazel",
    parse: parseModuleBazel,
    declares: (value: string) => `allows no Bazel newer than major ${value.split(".")[0]}`,
  },
};

function isDeclarationFile(name: string): name is keyof typeof FILES {
  return Object.hasOwn(FILES, name);
}

async function declarationFiles(root: string): Promise<{ file: string; name: keyof typeof FILES }[]> {
  const files: { file: string; name: keyof typeof FILES }[] = [];
  async function walk(directory: string, depth: number): Promise<void> {
    if (depth > MAXIMUM_DEPTH || files.length >= MAXIMUM_FILES) return;
    const entries = await readdir(directory, { withFileTypes: true }).catch(() => []);
    for (const entry of entries.sort((left, right) => left.name.localeCompare(right.name))) {
      // `isDirectory` and `isFile` are both false for a symbolic link, so links are never followed.
      if (entry.isDirectory() && !SKIPPED_DIRECTORIES.has(entry.name)) {
        await walk(join(directory, entry.name), depth + 1);
      } else if (entry.isFile() && isDeclarationFile(entry.name)) {
        files.push({ file: join(directory, entry.name), name: entry.name });
      }
    }
  }
  await walk(root, 0);
  return files;
}

function contains(rule: RegistryV2Rule, version: string): boolean {
  try {
    return ruleCovers(rule, version);
  } catch {
    return false;
  }
}

export const nixBazelDetector = defineDetector({
  apiVersion: DETECTOR_API_VERSION,
  id: "nix-bazel",
  inputs: { fileNames: Object.keys(FILES) },
  async scan(context: DetectorContext): Promise<DetectorFinding[]> {
    const files = await declarationFiles(context.root);
    if (files.length === 0) return [];
    const rules = validateRegistryV2(await loadDataFile("registry/infrastructure.json")).rules.filter(
      isComponentImpactRule,
    );
    const findings: DetectorFinding[] = [];
    for (const { file, name } of files) {
      const contents = await readFile(file, "utf8").catch(() => "");
      const { purl, parse, declares } = FILES[name];
      const path = relativePosix(context.root, file);
      for (const { value, line } of parse(contents)) {
        const rule = rules.find((item) => purlIdentity(item.purl) === purlIdentity(purl) && contains(item, value));
        if (rule) findings.push(ruleFinding(rule, path, line, `${path} ${declares(value)}. ${rule.summary}`));
      }
    }
    sortFindings(findings);
    return findings;
  },
});
