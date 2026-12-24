import assert from "node:assert/strict";
import { mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import test from "node:test";

import { pythonDetector } from "../src/detectors/python/index.js";
import { parseNotebook } from "../src/detectors/python/parse-notebook.js";

const samples = join(import.meta.dirname, "..", "..", "tests", "fixtures", "notebooks");

/** `rule line pointer`, and for usages `path:line`, sorted. */
async function report(root: string): Promise<string[]> {
  const findings = await pythonDetector.scan({ root });
  return findings
    .map(({ ruleId, location, usages }) =>
      [
        ruleId.replace("python.", ""),
        location.line,
        location.jsonPointer,
        ...(usages ?? []).map((usage) => `${usage.symbol}@${usage.location.line}`),
      ].join(" "),
    )
    .sort();
}

/** The file line holding `needle`, so the expectations survive re-serialising a sample. */
async function lineOf(sample: string, needle: string): Promise<number> {
  const contents = await readFile(join(samples, sample, "analysis.ipynb"), "utf8");
  return contents.split("\n").findIndex((line) => line.includes(needle)) + 1;
}

test("Jupyter: magics, imports, and the kernel version carry cell and line", async () => {
  const pip = await lineOf("jupyter", "%pip install");
  const conda = await lineOf("jupyter", "%conda install");
  const kernel = await lineOf("jupyter", '"version": "3.8.10"');
  const django = await lineOf("jupyter", "from django.conf");
  const crypto = await lineOf("jupyter", "import Crypto");
  assert.deepEqual(await report(join(samples, "jupyter")), [
    `package.django-3.2.eol ${pip} /cells/1/source/0 django@${django}`,
    `package.pycrypto.obsolete ${conda} /cells/3/source/0 Crypto@${crypto}`,
    `runtime.eol-3.9-and-older ${kernel} /metadata/language_info/version`,
  ]);
  const findings = await pythonDetector.scan({ root: join(samples, "jupyter") });
  // The kernel is a record of the last run, so the high runtime rule reports at medium.
  assert.equal(findings.find(({ ruleId }) => ruleId.includes("runtime"))?.severity, "medium");
  assert.match(findings.find(({ ruleId }) => ruleId.includes("django"))?.summary ?? "", /Notebook cell 2, line 1\./);
});

test("Colab: shell installs are read; strings, other-language cells, and a missing version are not", async () => {
  const pip = await lineOf("colab", "!pip install sklearn");
  const used = await lineOf("colab", '"import sklearn');
  assert.deepEqual(await report(join(samples, "colab")), [
    `package.sklearn.deprecated ${pip} /cells/0/source/0 sklearn@${used}`,
  ]);
});

test("Kaggle: options, chained commands, and variables are not packages", async () => {
  const pip = await lineOf("kaggle", "-m pip install");
  const used = await lineOf("kaggle", "import nose");
  const found = await report(join(samples, "kaggle"));
  assert.deepEqual(
    found.filter((entry) => entry.startsWith("package.")),
    [`package.nose.maintenance-only ${pip} /cells/0/source/0 nose@${used}`],
  );
});

test("untrusted notebooks: broken, oversized, and deeply nested files are reported, never thrown", async () => {
  assert.equal(parseNotebook("{"), undefined);
  assert.equal(parseNotebook(`${"[".repeat(100_000)}${"]".repeat(100_000)}`), undefined);
  assert.equal(parseNotebook('{"cells": {}}'), undefined);
  assert.equal(parseNotebook('{"cells": [{"cell_type": "code", "source": "%pip install nose"}]}')?.packages.length, 1);

  const single = parseNotebook('{"cells": [{"cell_type": "code", "source": "x = 1\\n\\n%pip install nose\\n"}]}');
  assert.equal(single?.packages[0]?.source.notebook.cellLine, 3);

  const root = await mkdtemp(join(tmpdir(), "offing-notebooks-"));
  try {
    await writeFile(join(root, "broken.ipynb"), "not json");
    await writeFile(join(root, "large.ipynb"), " ".repeat(10 * 1024 * 1024 + 1));
    const analysis = await pythonDetector.analyze({ root });
    assert.deepEqual(analysis.findings, []);
    assert.deepEqual(analysis.unclassified?.map(({ reference }) => reference).sort(), ["broken.ipynb", "large.ipynb"]);
  } finally {
    await rm(root, { recursive: true, force: true });
  }
});
