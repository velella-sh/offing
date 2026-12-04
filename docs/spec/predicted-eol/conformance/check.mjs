import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";

import Ajv2020 from "ajv/dist/2020.js";

function isCalendarDate(value) {
  if (!/^\d{4}-\d{2}-\d{2}$/.test(value)) return false;
  const timestamp = Date.parse(value);
  return Number.isFinite(timestamp) && new Date(timestamp).toISOString().slice(0, 10) === value;
}

const cdx = "offing:lifecycle:predictedEol:v1";
const spdx = "offing:predicted-eol:v1";

function* componentPredictions(component) {
  for (const { name, value } of component.properties ?? []) {
    if (name === cdx) yield JSON.parse(value);
  }
  for (const child of component.components ?? []) yield* componentPredictions(child);
}

function* interchangePredictions(document) {
  if (document.version === "2.1.0") {
    for (const run of document.runs) {
      const entries = run.properties?.offingPredictedEol;
      if (entries === undefined) continue;
      assert(Array.isArray(entries) && entries.length > 0, "SARIF prediction list must be nonempty");
      yield* entries;
    }
  } else if (document.bomFormat === "CycloneDX") {
    for (const component of document.components ?? []) yield* componentPredictions(component);
    if (document.metadata?.component) yield* componentPredictions(document.metadata.component);
  } else if (document.spdxVersion === "SPDX-2.3") {
    for (const pkg of document.packages ?? []) {
      for (const annotation of pkg.annotations ?? []) {
        if (!annotation.comment?.startsWith(spdx + ":")) continue;
        assert(annotation.annotator === "Tool: offing" && annotation.annotationType === "OTHER", "Invalid SPDX 2.3 annotation");
        yield JSON.parse(annotation.comment.slice(spdx.length + 1));
      }
    }
  } else if (document["@context"] === "https://spdx.org/rdf/3.0.1/spdx-context.jsonld") {
    for (const annotation of document["@graph"] ?? []) {
      if (annotation.comment !== spdx) continue;
      assert(annotation.type === "Annotation" && annotation.annotationType === "other" &&
        annotation.contentType === "application/json", "Invalid SPDX 3 annotation");
      yield JSON.parse(annotation.statement);
    }
  } else {
    throw new Error("Expected Forecast v1, SARIF 2.1.0, CycloneDX or SPDX JSON");
  }
}

function checkInterval({ date, interval }, index) {
  assert(
    interval.earliest <= date && date <= interval.latest,
    `predictions[${index}].interval must contain the modeled date`,
  );
}

function validator() {
  return new Ajv2020().addFormat("date", isCalendarDate);
}

export async function checkForecast(document, schemaPath = new URL("../../../../schemas/forecast.v1.schema.json", import.meta.url)) {
  const schema = JSON.parse(await readFile(schemaPath, "utf8"));
  const validate = validator().compile(schema);
  assert(validate(document), JSON.stringify(validate.errors));
  (document.predictions ?? []).forEach(checkInterval);
}

export async function checkInterchange(document, schemaPath = new URL("../../../../schemas/forecast.v1.schema.json", import.meta.url)) {
  const { $defs } = JSON.parse(await readFile(schemaPath, "utf8"));
  const validate = validator().compile({ $defs, $ref: "#/$defs/prediction" });
  const entries = [...interchangePredictions(document)];
  for (const [index, prediction] of entries.entries()) {
    assert(validate(prediction), JSON.stringify(validate.errors));
    checkInterval(prediction, index);
  }
  return entries.length;
}

if (process.argv[1] && import.meta.url === pathToFileURL(resolve(process.argv[1])).href) {
  const [, , document, schema] = process.argv;
  assert(document, "Usage: node check.mjs <document.json> [schema.json]");
  const value = JSON.parse(await readFile(document, "utf8"));
  if (value.schemaVersion === "ebb.forecast.v1") {
    await checkForecast(value, schema);
    console.log("Forecast v1 schema and prediction intervals passed");
  } else {
    console.log(`acc-predicted-eol: ${await checkInterchange(value, schema)} interchange predictions conform`);
  }
}
