import { basename } from "node:path";

import { versContains } from "@velella/ebb/purl";
import { validateRegistryV2, type RegistryV2Rule } from "@velella/ebb/registry";

import { loadDataFile } from "../ebb-data.js";
import { ruleFinding, sortFindings } from "../rule-finding.js";
import { defineDetector, DETECTOR_API_VERSION } from "../sdk.js";
import type { DetectorContext, DetectorFinding } from "../sdk.js";
import { sourceFiles } from "../source-files.js";
import { parseBrowserExtensions, type ExtensionManifest } from "./browser-extensions/parse.js";
import { readOptional } from "./read-optional.js";

/**
 * Browser extensions lifecycle detector: Manifest V2 and deprecated keys in a WebExtension `manifest.json`.
 * See docs/detectors/browser-extensions.md.
 */

const PURL_PREFIX = "pkg:generic/browser-extension/";
const MIGRATION_GUIDE = "https://developer.chrome.com/docs/extensions/develop/migrate";
const FIXTURE_DIRECTORY = /(?:^|\/)(?:fixtures|__fixtures__|testdata|vendor)\//;

/** `[browser, target]`, where target is `manifest` or `manifest-key/<key>`. */
function target(rule: RegistryV2Rule): [string, string] {
  const [browser = "", ...rest] = rule.purl.slice(PURL_PREFIX.length).split("/");
  return [browser, rest.join("/")];
}

function manifestFindings(rules: readonly RegistryV2Rule[], path: string, manifest: ExtensionManifest) {
  const applicable = rules.filter((rule) => rule.vers && versContains(rule.vers, manifest.version));
  const findings = applicable
    .filter((rule) => target(rule)[1] === "manifest")
    .map((rule) => {
      const firefox = manifest.gecko ? " Firefox still runs Manifest V2; this applies to the other browsers." : "";
      return ruleFinding(
        rule,
        path,
        manifest.line,
        `${path} declares Manifest V${manifest.version}. ${rule.summary}${firefox} Migration guide: ${MIGRATION_GUIDE}`,
      );
    });

  for (const { key, line } of manifest.keys) {
    const candidates = applicable.filter((rule) => target(rule)[1] === `manifest-key/${key}`);
    // One finding per key: Firefox's rule for a Gecko extension, Chrome's otherwise, else whichever browser has one.
    const rule =
      candidates.find((item) => target(item)[0] === (manifest.gecko ? "firefox" : "chrome")) ?? candidates[0];
    if (rule) findings.push(ruleFinding(rule, path, line, `${path} declares "${key}". ${rule.summary}`));
  }
  return findings;
}

export const browserExtensionsDetector = defineDetector({
  apiVersion: DETECTOR_API_VERSION,
  id: "browser-extensions",
  inputs: { fileNames: ["manifest.json"] },
  async scan(context: DetectorContext): Promise<DetectorFinding[]> {
    const files = (await sourceFiles(context.root, { include: (language) => language === "json" })).filter(
      (file) => basename(file.path) === "manifest.json" && !FIXTURE_DIRECTORY.test(file.path),
    );
    if (files.length === 0) return [];

    const rules = validateRegistryV2(await loadDataFile("registry/infrastructure.json")).rules.filter((rule) =>
      rule.purl.startsWith(PURL_PREFIX),
    );
    const findings: DetectorFinding[] = [];
    for (const file of files) {
      const contents = await readOptional(file.absolutePath);
      const manifest = contents === undefined ? undefined : parseBrowserExtensions(contents);
      if (manifest) findings.push(...manifestFindings(rules, file.path, manifest));
    }
    sortFindings(findings);
    return findings;
  },
});
