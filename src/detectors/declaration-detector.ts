import { readdir } from "node:fs/promises";
import { join } from "node:path";

import { purlIdentity } from "@velella/ebb/purl";
import { validateRegistryV2, type RegistryV2Rule } from "@velella/ebb/registry";

import { loadDataFile } from "../ebb-data.js";
import { isComponentImpactRule } from "../lifecycle-event.js";
import { relativePosix } from "../paths.js";
import { ruleFinding, sortFindings } from "../rule-finding.js";
import { defineDetector, DETECTOR_API_VERSION } from "../sdk.js";
import type { DetectorContext, DetectorFinding } from "../sdk.js";
import { readOptional } from "./read-optional.js";

/** A detector whose every input is one kind of file that declares a version, judged by one registry's rules. */

export interface Declaration {
  value: string;
  line: number;
}

export interface DeclarationFile {
  /** A base name, or `*.ext`. */
  name: string;
  purl: string;
  parse(contents: string): Declaration[];
  judge(rules: readonly RegistryV2Rule[], value: string): RegistryV2Rule | undefined;
  declares(value: string): string;
  /** The registry file that holds this kind's rules; infrastructure rules by default. */
  registry?: string;
}

const INFRASTRUCTURE = "registry/infrastructure.json";

const MAXIMUM_DEPTH = 8;
const MAXIMUM_FILES = 2000;
const SKIPPED_DIRECTORIES = new Set([".git", "node_modules", "vendor", "dist", "build", "fixtures", "testdata"]);

function matches(pattern: string, name: string): boolean {
  return pattern.startsWith("*") ? name.endsWith(pattern.slice(1)) : name === pattern;
}

async function declarationFiles(
  root: string,
  kinds: readonly DeclarationFile[],
): Promise<{ file: string; kind: DeclarationFile }[]> {
  const files: { file: string; kind: DeclarationFile }[] = [];
  async function walk(directory: string, depth: number): Promise<void> {
    if (depth > MAXIMUM_DEPTH || files.length >= MAXIMUM_FILES) return;
    const entries = await readdir(directory, { withFileTypes: true }).catch(() => []);
    for (const entry of entries.sort((left, right) => left.name.localeCompare(right.name))) {
      // `isDirectory` and `isFile` are both false for a symbolic link, so links are never followed.
      if (entry.isDirectory()) {
        if (!SKIPPED_DIRECTORIES.has(entry.name)) await walk(join(directory, entry.name), depth + 1);
        continue;
      }
      const kind = entry.isFile() ? kinds.find((item) => matches(item.name, entry.name)) : undefined;
      if (kind) files.push({ file: join(directory, entry.name), kind });
    }
  }
  await walk(root, 0);
  return files;
}

export function declarationDetector(id: string, kinds: readonly DeclarationFile[]) {
  return defineDetector({
    apiVersion: DETECTOR_API_VERSION,
    id,
    inputs: { fileNames: kinds.map((kind) => kind.name) },
    async scan(context: DetectorContext): Promise<DetectorFinding[]> {
      const files = await declarationFiles(context.root, kinds);
      if (files.length === 0) return [];
      const registries = [...new Set(files.map(({ kind }) => kind.registry ?? INFRASTRUCTURE))];
      const rules = (await Promise.all(registries.map(loadDataFile)))
        .flatMap((data) => validateRegistryV2(data).rules)
        .filter(isComponentImpactRule);
      const findings: DetectorFinding[] = [];
      for (const { file, kind } of files) {
        const contents = await readOptional(file);
        if (contents === undefined) continue;
        const path = relativePosix(context.root, file);
        const applicable = rules.filter((rule) => purlIdentity(rule.purl) === purlIdentity(kind.purl));
        for (const { value, line } of kind.parse(contents)) {
          const rule = kind.judge(applicable, value);
          if (rule) findings.push(ruleFinding(rule, path, line, `${path} ${kind.declares(value)}. ${rule.summary}`));
        }
      }
      sortFindings(findings);
      return findings;
    },
  });
}
