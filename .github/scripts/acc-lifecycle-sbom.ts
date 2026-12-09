import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { configureActiveData } from "@velella/ebb/data-source";
import { enrichSbom } from "@velella/ebb/sbom";

const binaryArg = process.argv[2];
if (!binaryArg) throw new Error("Usage: node acc-lifecycle-sbom.mjs <installed offing bin>");
const binary = resolve(binaryArg);
configureActiveData({ pinnedVersion: "bundled" });
const cwd = mkdtempSync(join(tmpdir(), "offing-lifecycle-sbom-"));
const creationInfo = {
  type: "CreationInfo",
  created: "2026-01-01T00:00:00Z",
  createdBy: ["urn:example:author"],
  specVersion: "3.0.1",
};
const purl = "pkg:generic/nodejs@21.0.0";
const samples = {
  cyclone: {
    bomFormat: "CycloneDX",
    specVersion: "1.6",
    version: 1,
    components: [{ type: "application", name: "nodejs", purl }],
  },
  spdx2: {
    spdxVersion: "SPDX-2.3",
    dataLicense: "CC0-1.0",
    SPDXID: "SPDXRef-DOCUMENT",
    name: "Example",
    documentNamespace: "https://example.com/offing/sbom",
    creationInfo: { created: creationInfo.created, creators: ["Organization: Example"] },
    packages: [
      {
        name: "nodejs",
        SPDXID: "SPDXRef-nodejs",
        downloadLocation: "NOASSERTION",
        externalRefs: [{ referenceCategory: "PACKAGE-MANAGER", referenceType: "purl", referenceLocator: purl }],
      },
    ],
  },
  spdx3: {
    "@context": "https://spdx.org/rdf/3.0.1/spdx-context.jsonld",
    "@graph": [
      {
        type: "SpdxDocument",
        spdxId: "urn:example:bom",
        name: "Example",
        creationInfo,
        element: ["urn:example:author", "urn:example:nodejs"],
      },
      { type: "Organization", spdxId: "urn:example:author", name: "Example", creationInfo },
      { type: "software_Package", spdxId: "urn:example:nodejs", name: "nodejs", software_packageUrl: purl, creationInfo },
    ],
  },
};

function offing(...args: string[]) {
  const options = { cwd, encoding: "utf8" } as const;
  if (binary.endsWith(".js")) return execFileSync(process.execPath, [binary, ...args], options);
  return execFileSync(binary, args, options);
}

interface EnrichedDocument {
  "@graph"?: { type: string; creationInfo?: { created?: string } }[];
  packages?: { annotations?: { annotationDate?: string }[] }[];
}

function compareWithEbb(name: string, input: unknown, document: EnrichedDocument, startedAt: number) {
  const annotations = name === "spdx3" ? (document["@graph"] ?? []).filter(({ type }) => type === "Annotation") : [];
  const stamp = document.packages?.[0]?.annotations?.[0]?.annotationDate ?? annotations[0]?.creationInfo?.created;
  if (name !== "cyclone") {
    assert.ok(stamp !== undefined && Date.parse(stamp) >= startedAt && Date.parse(stamp) <= Date.now(), "Expected an enrichment timestamp");
  }
  const expected = enrichSbom(input, undefined, stamp === undefined ? undefined : new Date(stamp));
  assert.equal(expected.summary.enriched, 1);
  assert.deepEqual(document, expected.document);
}

try {
  for (const [name, input] of Object.entries(samples)) {
    const original = JSON.stringify(input);
    const inputPath = join(cwd, `${name}.json`);
    const enrichedPath = join(cwd, `${name}.enriched.json`);
    writeFileSync(inputPath, original);
    const startedAt = Math.floor(Date.now() / 1000) * 1000;
    const enriched = offing("sbom", "enrich", inputPath, "--data-version", "bundled");
    assert.equal(readFileSync(inputPath, "utf8"), original);
    writeFileSync(enrichedPath, enriched);
    compareWithEbb(name, input, JSON.parse(enriched), startedAt);
    assert.deepEqual(JSON.parse(offing("sbom", "enrich", enrichedPath, "--data-version", "bundled")), JSON.parse(enriched));
    console.log(`${name}: matches Ebb and preserves the input`);
  }
  const cle = offing("export", "--format", "cle", "--data-version", "bundled");
  const documents = cle.trim().split("\n").map((line) => JSON.parse(line) as { identifier?: unknown; events?: unknown[] });
  assert.ok(documents.some(({ identifier, events }) => typeof identifier === "string" && (events?.length ?? 0) > 0));
  console.log("acc-lifecycle-sbom: CycloneDX, SPDX 2.3, SPDX 3.0.1 and CLE verified");
} finally {
  rmSync(cwd, { recursive: true, force: true });
}
