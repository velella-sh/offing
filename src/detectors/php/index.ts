import { isComponentImpactRule } from "../../lifecycle-event.js";
import { MISE_FILE_NAMES, MISE_FILES, miseDeclarations } from "../../version-files/mise.js";
import { PINNED_PHP_VERSION } from "./parse-php-runtime.js";
import { readFile, readdir } from "node:fs/promises";
import { basename, join } from "node:path";

import { loadDataFile } from "../../ebb-data.js";
import { relativePosix } from "../../paths.js";
import { validateRegistryV2 } from "@velella/ebb/registry";
import type { RegistryV2Rule } from "@velella/ebb/registry";
import { DETECTOR_API_VERSION } from "../../sdk.js";
import type {
  Detector,
  DetectorAnalysis,
  DetectorContext,
  DetectorFinding,
  DetectorInputs,
  DetectorUnclassifiedReference,
} from "../../sdk.js";
import { analyzeSourceUsage, findPhpDynamicReferences } from "../../source-usage.js";
import { parseVersLenient } from "@velella/ebb/purl";
import { parseComposerJson } from "./parse-composer-json.js";
import { parseComposerLock } from "./parse-composer-lock.js";
import { parseDrupalInfo } from "./parse-drupal-info.js";
import { ceilingRule, containingRule } from "../../version-ceiling.js";
import { purlIdentity } from "@velella/ebb/purl";
import { parseWordPressPlugin, parseWordPressReadme, parseWordPressVersion } from "./parse-wordpress.js";
import type { WordPressDeclaration } from "./parse-wordpress.js";
import { allowedPhpLines } from "./parse-php-constraint.js";
import { parsePhpVersion, parseToolVersions } from "./parse-php-runtime.js";
import { ruleCovers } from "../../verdict.js";

/**
 * Finds PHP release lines that are end of life, and Composer packages covered by a lifecycle rule.
 *
 * It reads the runtime pins in `.php-version`, `.tool-versions`, `composer.json` `require.php` and
 * `config.platform.php`, and `composer.lock` `platform.php`; direct packages in `composer.json` for rules that
 * cover every version; and resolved packages in `composer.lock`. An `abandoned` flag records what Composer wrote
 * and is not itself a finding. A package rule with usage matchers also lists quoted `require` and `include`
 * paths and `use` names of that package, and the qualified calls and constructors those matchers name
 * (`Class::method` and `new Class`). When such a finding exists, a require or include whose argument is not a
 * string literal is unclassified, as is `new $class` or `$class::method()`. Runtime end-of-life rules do not
 * name source usages. PHP, phpenv, asdf, and Composer are never run and nothing is fetched.
 *
 * Drupal core is also judged by constraint: `drupal/core` and `drupal/core-recommended` in `composer.json`, and
 * the core requirement of `*.info.yml` and `*.info` extension files, when no supported major is allowed.
 *
 * WordPress is read from plugin headers, `readme.txt`, and `wp-includes/version.php`. `Requires PHP` is a minimum,
 * so an ended line there is reported as low severity. PHP files are opened only where a plugin's main file can be.
 * Magento core is the `magento/product-*-edition` version in `composer.json` and `composer.lock`.
 */

const MAXIMUM_DEPTH = 8;
const MAXIMUM_FILES = 500;
const SKIPPED_DIRECTORIES = new Set([
  ".git",
  "node_modules",
  "vendor",
  "dist",
  "build",
  "target",
  ".venv",
  "venv",
  "fixtures",
  "__fixtures__",
  "testdata",
]);
const RUNTIME_PURL = "pkg:generic/php";
const MISE_PARSERS = new Map([
  [
    RUNTIME_PURL,
    ({ value, line }: { value: string; line: number }) => (PINNED_PHP_VERSION.test(value) ? [{ value, line }] : []),
  ],
]);
const COMPOSER_PURL_PREFIX = "pkg:composer/";
const DRUPAL_CORE = "drupal/core";
const DRUPAL_CORE_PACKAGES = new Set([DRUPAL_CORE, "drupal/core-recommended"]);
const DRUPAL_INFO = /\.info(?:\.yml)?$/;
/** Downloaded Drupal core and contributed extensions are third-party code. */
const DRUPAL_VENDORED = new Set(["core", "contrib"]);
const WORDPRESS_PURL = "pkg:github/wordpress/wordpress-develop";
const WORDPRESS_README = "readme.txt";
/** `wp-content/plugins` itself or one plugin directory below it. */
const WORDPRESS_PLUGINS = /(?:^|\/)wp-content\/(?:mu-)?plugins(?:\/[^/]+)?$/;
const MAGENTO_PURL = "pkg:github/magento/magento2";
const MAGENTO_COMMUNITY = "magento/product-community-edition";
const MAGENTO_ENTERPRISE = "magento/product-enterprise-edition";
const PHP_FILES = new Set([".php-version", ".tool-versions", ...MISE_FILES, "composer.json", "composer.lock"]);

/** Whether this file is one `scanFile` reads. `vendored` is true below a Drupal `core/` or `contrib/`. */
function isDeclarationFile(directory: string, name: string, plugin: boolean, vendored: boolean): boolean {
  if (PHP_FILES.has(name) || name === WORDPRESS_README) return true;
  if (name.endsWith(".php")) return plugin || (name === "version.php" && basename(directory) === "wp-includes");
  return !vendored && DRUPAL_INFO.test(name);
}

async function phpFiles(root: string): Promise<string[]> {
  const files: string[] = [];
  async function walk(directory: string, depth: number, vendored: boolean): Promise<void> {
    if (depth > MAXIMUM_DEPTH || files.length >= MAXIMUM_FILES) return;
    let entries;
    try {
      entries = await readdir(directory, { withFileTypes: true });
    } catch {
      return;
    }
    const relative = relativePosix(root, directory);
    const plugin = depth === 0 || entries.some((e) => e.name === WORDPRESS_README) || WORDPRESS_PLUGINS.test(relative);
    for (const entry of entries.sort((left, right) => left.name.localeCompare(right.name))) {
      if (entry.isSymbolicLink()) continue;
      if (entry.isDirectory()) {
        if (!SKIPPED_DIRECTORIES.has(entry.name))
          await walk(join(directory, entry.name), depth + 1, vendored || DRUPAL_VENDORED.has(entry.name));
      } else if (entry.isFile() && isDeclarationFile(directory, entry.name, plugin, vendored)) {
        files.push(join(directory, entry.name));
      }
    }
  }
  await walk(root, 0, false);
  return files;
}

/** The phpenv prefix is not part of a PHP version. */
function runtimeVersion(value: string): string {
  return value.startsWith("php-") ? value.slice("php-".length) : value;
}

/** The first rule whose VERS range contains the version. A rule whose VERS is malformed is skipped. */
function firstMatchingRule(rules: readonly RegistryV2Rule[], version: string): RegistryV2Rule | undefined {
  for (const rule of rules) {
    try {
      if (ruleCovers(rule, version)) return rule;
    } catch {
      continue;
    }
  }
  return undefined;
}

/** True for a rule that names every version of a package; false for one that lists specific versions. */
function coversEveryVersion(rule: RegistryV2Rule): boolean {
  try {
    return parseVersLenient(rule.vers).all;
  } catch {
    return false;
  }
}

type RuleList = readonly RegistryV2Rule[];

/** Findings and the rules that still need their usages matched, collected while the files are read. */
interface ScanState {
  readonly findings: DetectorFinding[];
  readonly withUsage: Array<{ id: string; rule: RegistryV2Rule }>;
}

function reportFinding(state: ScanState, rule: RegistryV2Rule, path: string, line: number, summary: string): void {
  const id = `${rule.id}:${path}:${line}`;
  state.findings.push({
    id,
    ruleId: rule.id,
    title: rule.title,
    summary,
    severity: rule.severity,
    location: { path, line },
    ...(rule.replacement ? { replacement: rule.replacement } : {}),
    ...(rule.deadline ? { deadline: rule.deadline } : {}),
    ...(rule.migration ? { migration: rule.migration } : {}),
    sources: rule.sources,
  });
  if ((rule.usage ?? []).length > 0) state.withUsage.push({ id, rule });
}

/** Splits the registry into runtime rules and package rules keyed by the decoded Composer package name. */
function indexRules(rules: RuleList): {
  runtimeRules: RuleList;
  packageRules: Map<string, RegistryV2Rule[]>;
  wordpressRules: RuleList;
  magentoRules: RuleList;
} {
  const packageRules = new Map<string, RegistryV2Rule[]>();
  for (const rule of rules) {
    if (!rule.purl.startsWith(COMPOSER_PURL_PREFIX)) continue;
    const name = decodeURIComponent(rule.purl.slice(COMPOSER_PURL_PREFIX.length));
    const existing = packageRules.get(name);
    if (existing) existing.push(rule);
    else packageRules.set(name, [rule]);
  }
  return {
    runtimeRules: rules.filter((rule) => rule.purl === RUNTIME_PURL),
    packageRules,
    wordpressRules: rules.filter((rule) => purlIdentity(rule.purl) === purlIdentity(WORDPRESS_PURL)),
    magentoRules: rules.filter((rule) => purlIdentity(rule.purl) === purlIdentity(MAGENTO_PURL)),
  };
}

/** A PHP runtime pin: the first runtime rule whose range contains it is reported with the given verb. */
function reportRuntime(
  state: ScanState,
  runtimeRules: RuleList,
  path: string,
  declaration: { value: string; line: number },
  verb: string,
): void {
  const version = runtimeVersion(declaration.value);
  const rule = firstMatchingRule(runtimeRules, version) ?? endOfLifeCeiling(runtimeRules, version);
  if (rule) reportFinding(state, rule, path, declaration.line, `${path} ${verb} PHP ${version}. ${rule.summary}`);
}

/** True for a line that has already ended, not one with a scheduled date. */
function isRetired({ event }: RegistryV2Rule): boolean {
  return event === "end-of-life" || event === "end-of-support";
}

/**
 * A constraint such as `^7.3` that can only resolve to end-of-life releases: the rule of the newest line it
 * allows. A constraint that also allows a supported or unjudged line returns nothing.
 */
function endOfLifeCeiling(runtimeRules: RuleList, constraint: string): RegistryV2Rule | undefined {
  const lines = allowedPhpLines(constraint);
  if (!lines) return undefined;
  const retired = runtimeRules.filter(isRetired);
  const rules = lines.map((line) => firstMatchingRule(retired, `${line}.0`));
  if (rules.some((rule) => rule === undefined)) return undefined;
  return rules[rules.length - 1];
}

/** A Drupal core constraint that allows only end-of-life majors. */
function reportDrupalCore(
  state: ScanState,
  packageRules: ReadonlyMap<string, RegistryV2Rule[]>,
  path: string,
  declaration: { value: string; line: number },
  declares: string,
): void {
  const rule = ceilingRule(packageRules.get(DRUPAL_CORE) ?? [], declaration.value, 0);
  if (rule) reportFinding(state, rule, path, declaration.line, `${path} ${declares}. ${rule.summary}`);
}

/** A WordPress header or core version. `Requires PHP` names the oldest PHP accepted, not the one that runs. */
function reportWordPress(
  state: ScanState,
  rules: ReturnType<typeof indexRules>,
  path: string,
  { kind, value, line }: WordPressDeclaration,
): void {
  const version = value.split(".").length === 2 ? `${value}.0` : value;
  if (kind === "requires-php") {
    const rule = firstMatchingRule(rules.runtimeRules.filter(isRetired), value);
    if (rule)
      reportFinding(
        state,
        { ...rule, severity: "low" },
        path,
        line,
        `${path} declares PHP ${value} as its minimum. ${rule.summary}`,
      );
    return;
  }
  const rule = containingRule(rules.wordpressRules, version);
  const declares = kind === "core" ? "ships" : "was tested up to";
  if (rule) reportFinding(state, rule, path, line, `${path} ${declares} WordPress ${value}. ${rule.summary}`);
}

/** Magento core, when the declared edition allows only ended lines. */
function reportMagento(
  state: ScanState,
  magentoRules: RuleList,
  path: string,
  { name, value, line }: { name: string; value: string; line: number },
): void {
  if (name !== MAGENTO_COMMUNITY) return;
  const rule = ceilingRule(magentoRules, value, 1);
  if (rule) reportFinding(state, rule, path, line, `${path} declares ${name} ${value}. ${rule.summary}`);
}

/** A direct `composer.json` package: only rules that name every version of the package apply. */
function reportDeclaredPackage(
  state: ScanState,
  packageRules: ReadonlyMap<string, RegistryV2Rule[]>,
  path: string,
  declaration: { name: string; value: string; line: number },
): void {
  if (DRUPAL_CORE_PACKAGES.has(declaration.name))
    reportDrupalCore(state, packageRules, path, declaration, `declares ${declaration.name} ${declaration.value}`);
  for (const rule of packageRules.get(declaration.name) ?? []) {
    if (coversEveryVersion(rule))
      reportFinding(
        state,
        rule,
        path,
        declaration.line,
        `${path} declares ${declaration.name} ${declaration.value}. ${rule.summary}`,
      );
  }
}

/** A locked package version: the first rule whose range contains the resolved version is reported. */
function reportResolvedPackage(
  state: ScanState,
  packageRules: ReadonlyMap<string, RegistryV2Rule[]>,
  path: string,
  declaration: { name: string; value: string; line: number },
): void {
  const rule = firstMatchingRule(packageRules.get(declaration.name) ?? [], declaration.value);
  if (rule)
    reportFinding(
      state,
      rule,
      path,
      declaration.line,
      `${path} resolves ${declaration.name} ${declaration.value}. ${rule.summary}`,
    );
}

function scanComposerJson(
  state: ScanState,
  { runtimeRules, packageRules, magentoRules }: ReturnType<typeof indexRules>,
  path: string,
  contents: string,
): void {
  for (const declaration of parseComposerJson(contents)) {
    if (declaration.kind === "require-php") reportRuntime(state, runtimeRules, path, declaration, "requires");
    else if (declaration.kind === "platform-php") reportRuntime(state, runtimeRules, path, declaration, "pins");
    else {
      reportDeclaredPackage(state, packageRules, path, declaration);
      reportMagento(state, magentoRules, path, declaration);
      // Enterprise rules list versions, which `reportDeclaredPackage` leaves to the lockfile.
      if (declaration.name === MAGENTO_ENTERPRISE) {
        const rule = ceilingRule(packageRules.get(MAGENTO_ENTERPRISE) ?? [], declaration.value, 2);
        if (rule)
          reportFinding(
            state,
            rule,
            path,
            declaration.line,
            `${path} declares ${declaration.name} ${declaration.value}. ${rule.summary}`,
          );
      }
    }
  }
}

function scanComposerLock(
  state: ScanState,
  { runtimeRules, packageRules, magentoRules }: ReturnType<typeof indexRules>,
  path: string,
  contents: string,
): void {
  for (const declaration of parseComposerLock(contents)) {
    if (declaration.kind === "platform-php") reportRuntime(state, runtimeRules, path, declaration, "resolves");
    else {
      reportResolvedPackage(state, packageRules, path, declaration);
      reportMagento(state, magentoRules, path, declaration);
    }
  }
}

/** Reads one PHP, Drupal, or WordPress file, whichever it is, and reports what it declares. */
function scanFile(
  state: ScanState,
  rules: ReturnType<typeof indexRules>,
  name: string,
  path: string,
  contents: string,
): void {
  const { runtimeRules, packageRules } = rules;
  if (name === ".php-version") {
    for (const declaration of parsePhpVersion(contents)) reportRuntime(state, runtimeRules, path, declaration, "pins");
  } else if (name === ".tool-versions") {
    for (const declaration of parseToolVersions(contents))
      reportRuntime(state, runtimeRules, path, declaration, "pins");
  } else if (name === "composer.json") {
    scanComposerJson(state, rules, path, contents);
  } else if (name === "composer.lock") {
    scanComposerLock(state, rules, path, contents);
  } else if (name === WORDPRESS_README || name.endsWith(".php")) {
    const parse =
      name === WORDPRESS_README
        ? parseWordPressReadme
        : path.endsWith("wp-includes/version.php")
          ? parseWordPressVersion
          : parseWordPressPlugin;
    for (const declaration of parse(contents)) reportWordPress(state, rules, path, declaration);
  } else {
    const core = parseDrupalInfo(contents);
    if (core) reportDrupalCore(state, packageRules, path, core, `requires Drupal core ${core.value}`);
  }
}

/** Matches the usage rules of every finding that has them, and lists the dynamic references that block a match. */
async function attachUsages(root: string, state: ScanState): Promise<DetectorUnclassifiedReference[]> {
  if (state.withUsage.length === 0) return [];
  const analyses = new Map(
    (
      await analyzeSourceUsage(
        root,
        state.withUsage.map((item) => ({
          id: item.id,
          matchers: item.rule.usage ?? [],
        })),
      )
    ).map((analysis) => [analysis.contractId, analysis]),
  );
  for (const finding of state.findings) {
    const analysis = analyses.get(finding.id);
    if (analysis)
      Object.assign(finding, {
        usages: analysis.usages,
        impact: analysis.impact,
      });
  }
  return (await findPhpDynamicReferences(root)).map((reference) => ({
    component: "php",
    reference: reference.reference,
    reason: reference.reason,
    location: {
      path: reference.path,
      line: reference.line,
      column: reference.column,
    },
  }));
}

/** By path, then line, then id. */
function compareFindings(left: DetectorFinding, right: DetectorFinding): number {
  if (left.location.path !== right.location.path) return left.location.path < right.location.path ? -1 : 1;
  return (left.location.line ?? 0) - (right.location.line ?? 0) || left.id.localeCompare(right.id);
}

export class PhpDetector implements Detector {
  readonly apiVersion = DETECTOR_API_VERSION;
  readonly id = "php";
  /** The files `scan` may read; conformance fails a scan that reads another. */
  readonly inputs: DetectorInputs = {
    fileNames: [
      ".php-version",
      ".tool-versions",
      ...MISE_FILES,
      "composer.json",
      "composer.lock",
      "*.info",
      "*.info.yml",
      "*.php",
      WORDPRESS_README,
    ],
    sourceExtensions: [".php"],
  };

  /** `loadRules` lets tests supply rules; by default they come from the bundled or downloaded `registry/php.json`. */
  constructor(
    private readonly loadRules: () => Promise<RegistryV2Rule[]> = async () =>
      validateRegistryV2(await loadDataFile("registry/php.json")).rules,
  ) {}

  async scan(context: DetectorContext): Promise<DetectorFinding[]> {
    return [...(await this.analyze(context)).findings];
  }

  async analyze(context: DetectorContext): Promise<DetectorAnalysis> {
    const files = await phpFiles(context.root);
    if (files.length === 0) return { findings: [], unclassified: [] };

    const rules = indexRules((await this.loadRules()).filter(isComponentImpactRule));
    const state: ScanState = { findings: [], withUsage: [] };
    const unclassified: DetectorUnclassifiedReference[] = [];
    for (const file of files) {
      let contents: string;
      try {
        contents = await readFile(file, "utf8");
      } catch {
        continue;
      }
      const path = relativePosix(context.root, file);
      if (MISE_FILE_NAMES.has(basename(file))) {
        for (const declaration of miseDeclarations(path, contents, MISE_PARSERS, unclassified))
          reportRuntime(state, rules.runtimeRules, path, declaration, "pins");
        continue;
      }
      scanFile(state, rules, basename(file), path, contents);
    }

    unclassified.push(...(await attachUsages(context.root, state)));
    state.findings.sort(compareFindings);
    return { findings: state.findings, unclassified };
  }
}

export const phpDetector = new PhpDetector();
