import assert from "node:assert/strict";
import { mkdirSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import process from "node:process";
import test from "node:test";
import ts from "typescript";

import { commands } from "../src/commands/index.generated.js";
import { renderHelp } from "../src/completions.js";
import type { ScanResult } from "../src/domain.js";
import { CATALOGS, environmentLanguage, setLanguage, takeLanguageFlag } from "../src/i18n.js";
import { renderText } from "../src/reporters/text.js";
import { runCli } from "./cli-runner.js";

/** Files whose every sentence must go through `t()`. Add a file here when its messages move into the catalog. */
const TRANSLATED_FILES = [
  "src/reporters/text.ts",
  "src/onboarding/first-run.ts",
  "src/commands/doctor.ts",
  "src/commands/fix.ts",
  "src/commands/fleet.ts",
  "src/commands/init.ts",
  "src/commands/plan.ts",
  "src/commands/receipt.ts",
  "src/commands/setup.ts",
  "src/commands/watch.ts",
  "src/doctor.ts",
  "src/errors.ts",
  "src/fix-show.ts",
  "src/fix/verify.ts",
  "src/plan-render.ts",
  "src/watch.ts",
  "src/watch-board.ts",
];
/** Command metadata (`--help` translates its comments) and names that read the same in every language. */
const ENGLISH_PROPERTIES = new Set(["usage", "example"]);
const PROPER_NAMES = new Set(["GitHub Actions", "GitLab CI"]);
/** `renderMigrationPacketText` and `renderUpgradePath` are read by coding agents and stay English. */
const ENGLISH_FUNCTIONS = new Set(["renderMigrationPacketText", "renderUpgradePath"]);
const SENTENCE = /[A-Za-z]{2,} [A-Za-z]{2,}/;

function parse(file: string): ts.SourceFile {
  return ts.createSourceFile(file, readFileSync(file, "utf8"), ts.ScriptTarget.Latest, true);
}

function visit(node: ts.Node, each: (node: ts.Node) => boolean): void {
  if (each(node)) ts.forEachChild(node, (child) => visit(child, each));
}

const isTranslation = (node: ts.Node): node is ts.CallExpression =>
  ts.isCallExpression(node) && ts.isIdentifier(node.expression) && node.expression.text === "t";

/** Every message the CLI asks for: literal `t()` arguments and the `# comment` of each rendered `--help` line. */
function sourceMessages(): Set<string> {
  const messages = new Set<string>();
  for (const name of readdirSync("src", { recursive: true, encoding: "utf8" })) {
    if (!name.endsWith(".ts")) continue;
    visit(parse(join("src", name)), (node) => {
      const argument = isTranslation(node) ? node.arguments[0] : undefined;
      if (argument && ts.isStringLiteralLike(argument)) messages.add(argument.text);
      return true;
    });
  }
  for (const [, comment] of renderHelp(commands).matchAll(/\s+# (.*)$/gm)) if (comment) messages.add(comment);
  return messages;
}

const placeholders = (text: string): string[] => (text.match(/\{\w+\}/g) ?? []).sort();

test("every catalog translates exactly the messages the source uses, with the same placeholders", () => {
  const messages = sourceMessages();
  for (const [language, catalog] of Object.entries(CATALOGS)) {
    const missing = [...messages].filter((message) => !Object.hasOwn(catalog, message));
    const stale = Object.keys(catalog).filter((message) => !messages.has(message));
    assert.deepEqual({ language, missing, stale }, { language, missing: [], stale: [] });
    for (const [message, translation] of Object.entries(catalog)) {
      assert.deepEqual(placeholders(translation), placeholders(message), `${language}: ${message}`);
    }
  }
});

test("translated files hold no sentence outside t()", () => {
  const untranslated: string[] = [];
  for (const file of TRANSLATED_FILES) {
    visit(parse(file), (node) => {
      if (isTranslation(node) || ts.isImportDeclaration(node)) return false;
      if (ts.isFunctionDeclaration(node) && ENGLISH_FUNCTIONS.has(node.name?.text ?? "")) return false;
      if (ts.isPropertyAssignment(node) && ENGLISH_PROPERTIES.has(node.name.getText())) return false;
      if (ts.isStringLiteralLike(node) || ts.isTemplateLiteralToken(node)) {
        if (SENTENCE.test(node.text) && !PROPER_NAMES.has(node.text)) untranslated.push(`${file}: ${node.text}`);
      }
      return true;
    });
  }
  assert.deepEqual(untranslated, []);
});

const result: ScanResult = {
  schemaVersion: "offing.scan.v1",
  root: "/repository",
  scannedAt: "2026-11-01T00:00:00.000Z",
  findings: [
    {
      id: "npm:request:1",
      ruleId: "npm.request",
      detector: "npm",
      title: "request is deprecated",
      summary: "The package is deprecated.",
      severity: "high",
      confidence: "range",
      location: { path: "package.json", line: 4 },
      sources: [{ title: "Vendor notice", url: "https://example.com/notice" }],
      replacement: "fetch",
      deadline: "2026-12-01",
    },
  ],
  diagnostics: [],
  data: {
    source: "bundled",
    version: "2026.11.01",
    createdAt: null,
    reviewedThrough: "2026-10-31",
    ageDays: 1,
    stale: false,
  },
};

// Regenerate with `UPDATE_GOLDEN=1 npm test` and review the diff.
for (const language of Object.keys(CATALOGS)) {
  test(`snapshot: ${language}`, (context) => {
    context.after(() => setLanguage("en"));
    setLanguage(language);
    const help = renderHelp(commands).split("\n").slice(0, 8).join("\n");
    const actual = `${help}\n---\n${renderText(result, { firstRun: true })}\n`;
    const path = join("tests", "fixtures", "i18n", `${language}.txt`);
    if (process.env.UPDATE_GOLDEN === "1") {
      mkdirSync(join("tests", "fixtures", "i18n"), { recursive: true });
      writeFileSync(path, actual);
    }
    assert.equal(actual, readFileSync(path, "utf8"));
  });
}

const stableJson = (text: string): unknown => JSON.parse(text.replace(/"scannedAt": "[^"]*"/, '"scannedAt": ""'));

test("--lang and LANG translate text output and leave JSON identical", async () => {
  const english = await runCli(["scan", "--demo", "--json"], { env: { LANG: "C", LC_ALL: "", LC_MESSAGES: "" } });
  for (const language of Object.keys(CATALOGS)) {
    const json = await runCli(["scan", "--demo", "--json", "--lang", language]);
    assert.equal(json.code, english.code);
    assert.deepEqual(stableJson(json.stdout), stableJson(english.stdout), language);

    const text = await runCli(["scan", "--demo", `--lang=${language}`]);
    const heading = CATALOGS[language as keyof typeof CATALOGS]["Offing scan"];
    assert.ok(heading !== undefined && text.stdout.includes(heading), language);
  }
  const fromEnvironment = await runCli(["--help"], { env: { LANG: "es_ES.UTF-8", LC_ALL: "", LC_MESSAGES: "" } });
  assert.match(fromEnvironment.stdout, /^Uso:$/m);
});

test("usage errors stay English in JSON, and an unknown --lang is rejected", async () => {
  const failed = await runCli(["scan", "--demo", "extra", "--json", "--lang", "fa"]);
  assert.equal(failed.code, 2);
  assert.match(failed.stdout, /--demo does not take a path argument\./);

  const unknown = await runCli(["scan", "--demo", "--lang", "fr"]);
  assert.equal(unknown.code, 2);
  assert.match(unknown.stderr, /Unknown language for --lang: fr/);
});

test("language selection follows the flag, then the POSIX locale variables", () => {
  assert.equal(environmentLanguage({ LC_ALL: "ja_JP.UTF-8", LANG: "es_ES" }), "ja");
  assert.equal(environmentLanguage({ LANG: "pt_BR.UTF-8" }), "pt");
  assert.equal(environmentLanguage({ LANG: "de_DE" }), "en");
  assert.equal(environmentLanguage({}), "en");
  assert.deepEqual(takeLanguageFlag(["scan", "--lang", "zh", "."], 4), { args: ["scan", "."], flag: "zh" });
  assert.deepEqual(takeLanguageFlag(["scan", "--lang"], 2), { args: ["scan"], flag: "" });
  assert.deepEqual(takeLanguageFlag(["guard", "npm", "--lang", "x"], 1).flag, undefined);
});
