import assert from "node:assert/strict";
import { after, test } from "node:test";

import type { Finding, ScanResult } from "../src/domain.js";
import { pythonRenamesFixer } from "../src/fix/index.js";
import { apply, assertParses, cleanup, plan as planCodemod, repository } from "./codemod-helpers.js";

// Shapes a scan finding can point the python-renames codemod at, beyond the fixture rows: attribute
// references without a call, parenthesized receivers, star and aliased imports, and locations that do
// not hold the reported symbol. Each finding is built by hand so the reported location is exact.

after(cleanup);

const configparserRule = "python.symbol.configparser.safeconfigparser";
const aliasRule = "python.symbol.unittest.removed-aliases";

/** Applies the planned patch and returns the fixed file, after checking it still parses. */
async function fixed({ root, diff, reasons }: Planned): Promise<string> {
  assert.deepEqual(reasons, []);
  assert.ok(diff !== undefined, "a patch is planned");
  const text = await apply(root, diff);
  await assertParses(text);
  return text;
}

/** The one-based line and column of the first occurrence of `needle`. */
function at(source: string, needle: string): { line: number; column: number } {
  const offset = source.indexOf(needle);
  assert.notEqual(offset, -1, `${needle} is in the source`);
  const before = source.slice(0, offset);
  const line = before.split("\n").length;
  return { line, column: offset - before.lastIndexOf("\n") };
}

interface Planned {
  root: string;
  diff: string | undefined;
  reasons: string[];
}

async function planFinding(
  source: string,
  options: { ruleId?: string; symbol?: string; needle: string; path?: string },
): Promise<Planned> {
  const root = await repository({ "app.py": source });
  const ruleId = options.ruleId ?? configparserRule;
  const location = { path: options.path ?? "app.py", ...at(source, options.needle) };
  const finding = {
    id: `${ruleId}:${location.path}:${location.line}:${location.column}`,
    ruleId,
    detector: "python",
    title: "Removed name",
    summary: "",
    severity: "high",
    confidence: "exact",
    location,
    sources: [],
    usages: [
      {
        kind: "symbol",
        language: "python",
        symbol: options.symbol ?? "configparser.SafeConfigParser",
        location,
        excerpt: "",
      },
    ],
  } as Finding;
  const result: ScanResult = {
    schemaVersion: "offing.scan.v1",
    root,
    scannedAt: "2026-12-01T00:00:00.000Z",
    findings: [finding],
    diagnostics: [],
  };
  const reasons: string[] = [];
  const patches = await pythonRenamesFixer.plan(result, (_finding, reason) => reasons.push(reason));
  assert.ok(patches.length <= 1);
  return { root, diff: patches[0]?.diff, reasons };
}

const notDirectCall = /The call at the reported location is not a direct `configparser\.SafeConfigParser` access\./;
const notDirectUsage = /The usage at the reported location is not a direct `configparser\.SafeConfigParser` access\./;

test("an attribute reference without a call is renamed in place", async () => {
  const planned = await planFinding("import configparser\n\ncls = configparser.SafeConfigParser\n", {
    needle: "configparser.Safe",
  });
  assert.equal(await fixed(planned), "import configparser\n\ncls = configparser.ConfigParser\n");
});

test("a parenthesized module receiver is followed to the call", async () => {
  const source = "import configparser\n\nparser = (configparser).SafeConfigParser()\n";
  const planned = await planFinding(source, { needle: "configparser)." });
  assert.equal(await fixed(planned), "import configparser\n\nparser = (configparser).ConfigParser()\n");
});

test("a name bound by both a plain and an aliased import is renamed at every import", async () => {
  const source =
    "from configparser import SafeConfigParser, SafeConfigParser as Legacy\n\nparser = SafeConfigParser()\n";
  const planned = await planFinding(source, { needle: "SafeConfigParser()" });
  assert.equal(
    await fixed(planned),
    "from configparser import ConfigParser, ConfigParser as Legacy\n\nparser = ConfigParser()\n",
  );
});

test("locations that do not hold a direct access to the removed name are refused with the reason", async () => {
  const cases: [string, string, RegExp][] = [
    ["import configparser\n\nparser = configparser.RawConfigParser()\n", "configparser.Raw", notDirectCall],
    ["parsers = [dict]\n\nparser = parsers[0]()\n", "parsers[0]()", notDirectCall],
    ["import configparser\n\ncls = configparser.RawConfigParser\n", "configparser.Raw", notDirectUsage],
    ["value = 42\n", "42", notDirectUsage],
    [
      "from configparser import *\n\nparser = SafeConfigParser()\n",
      "SafeConfigParser()",
      /`SafeConfigParser` is not bound by a direct `from configparser import SafeConfigParser` statement/,
    ],
  ];
  for (const [source, needle, reason] of cases) {
    const { diff, reasons } = await planFinding(source, { needle });
    assert.equal(diff, undefined, source);
    assert.equal(reasons.length, 1, source);
    assert.match(reasons[0] ?? "", reason, source);
  }
});

test("a finding in a file that does not exist is declined without a patch", async () => {
  const { diff, reasons } = await planFinding("import configparser\n", { needle: "configparser", path: "gone.py" });
  assert.equal(diff, undefined);
  assert.equal(reasons.length, 1);
});

test("a reported alias finding is rewritten, and one at a call of the current name is refused", async () => {
  const source = [
    "import unittest",
    "",
    "class T(unittest.TestCase):",
    "    def test(self):",
    "        self.assertEqual(1, 1)",
    "        self.assertEquals(2, 2)",
    "",
  ].join("\n");
  const rewritten = await planFinding(source, {
    ruleId: aliasRule,
    symbol: "unittest.assertEquals",
    needle: "assertEquals(",
  });
  assert.equal(await fixed(rewritten), source.replace("assertEquals(2, 2)", "assertEqual(2, 2)"));

  const refused = await planFinding(source, {
    ruleId: aliasRule,
    symbol: "unittest.assertEquals",
    needle: "assertEqual(",
  });
  assert.equal(refused.diff, undefined);
  assert.deepEqual(refused.reasons, ["No `assertEquals()` method call is at the reported location."]);
});

test("bare alias calls through a star or aliased unittest import outside a TestCase are refused", async () => {
  const outside = /The `assertEquals\(\)` call is not inside a class that subclasses unittest\.TestCase/;
  for (const source of [
    "from unittest import *\n\nassertEquals(1, 1)\n",
    "from unittest import assertEquals as same\n\nsame(1, 1)\n",
  ]) {
    const { patches, refusals } = await planCodemod({ "app.py": source }, "python-renames");
    assert.deepEqual(patches, [], source);
    assert.equal(refusals.length, 1, source);
    assert.match(refusals[0]?.reason ?? "", outside, source);
    assert.equal(refusals[0]?.line, 3, source);
  }
  // A plain function call that is neither an alias nor imported from unittest is left alone.
  const unrelated = await planCodemod({ "app.py": "from unittest import *\n\nprint(1)\n" }, "python-renames");
  assert.deepEqual(unrelated.refusals, []);
});
