import { readdir } from "node:fs/promises";
import { basename, join } from "node:path";

import { child, children, parseXml, type XmlElement } from "../../detectors/java/xml.js";
import { relativePosix } from "../../paths.js";
import { maskCodeLine, type MaskState } from "../../usage/masking.js";
import { parseSource } from "../../usage/tree-sitter.js";
import type { Node } from "../../usage/vendor/tree-sitter/tree-sitter.js";
import { defineCodemod } from "../kit/define.js";
import type { FilePatch, Refuse } from "../types.js";
import { type Edit, patchFor } from "./shared/edits.js";
import { readRepositoryFile, readRepositoryText } from "./shared/source.js";
import { refusalAt } from "./shared/targets.js";

const RULE = { id: "java.jakarta.namespace", title: "Move javax to jakarta", severity: "high" } as const;

const SKIPPED = new Set([".git", "node_modules", "vendor", "dist", "build", "target", "out", ".gradle"]);
const SKIPPED_FIXTURES = new Set(["fixtures", "__fixtures__", "testdata"]);
const BUILD_FILES = new Set(["pom.xml", "build.gradle", "build.gradle.kts"]);
const RESOURCE = /\.(?:xml|properties|ya?ml|jsp|jspx|tag|tld)$|(?:^|\/)META-INF\/services\/javax\./;

const MOVED =
  /^javax\.(?:servlet|persistence|validation|ws\.rs|inject|ejb|el|enterprise|faces|interceptor|jms|json|mail|batch|decorator|resource|websocket|activation|jws|mvc|xml\.(?:bind|soap|ws)|security\.(?:enterprise|jacc|auth\.message)|annotation\.(?:security|sql|(?:PostConstruct|PreDestroy|Resources?|Generated|Priority|ManagedBean)\b)|transaction(?!\.xa\b))(?![\w$])/;
const MOVED_ANYWHERE = new RegExp(String.raw`\b${MOVED.source.slice(1)}`);

interface Target {
  to: string;
  version: string;
  managed: boolean;
}

const target = (to: string, version: string, managed = true): Target => ({ to, version, managed });

const COORDINATES: Readonly<Record<string, Target>> = {
  "javax.servlet:javax.servlet-api": target("jakarta.servlet:jakarta.servlet-api", "6.0.0"),
  "javax.persistence:javax.persistence-api": target("jakarta.persistence:jakarta.persistence-api", "3.1.0"),
  "javax.validation:validation-api": target("jakarta.validation:jakarta.validation-api", "3.0.2"),
  "javax.annotation:javax.annotation-api": target("jakarta.annotation:jakarta.annotation-api", "2.1.1"),
  "javax.inject:javax.inject": target("jakarta.inject:jakarta.inject-api", "2.0.1", false),
  "javax.transaction:javax.transaction-api": target("jakarta.transaction:jakarta.transaction-api", "2.0.1"),
  "javax.ws.rs:javax.ws.rs-api": target("jakarta.ws.rs:jakarta.ws.rs-api", "3.1.0"),
  "javax.xml.bind:jaxb-api": target("jakarta.xml.bind:jakarta.xml.bind-api", "4.0.0"),
  "javax.websocket:javax.websocket-api": target("jakarta.websocket:jakarta.websocket-api", "2.1.1"),
  "javax.json:javax.json-api": target("jakarta.json:jakarta.json-api", "2.1.3"),
};
const STAYS = new Set(["javax.cache", "javax.money"]);
const ANNOTATIONS = "javax.annotation:javax.annotation-api";
const GENERATED = `\`${ANNOTATIONS}\` stays: generated gRPC code may import \`javax.annotation.Generated\`.`;
const NO_SUCCESSOR = "has no one-to-one Jakarta artifact; choose the replacement by hand.";

interface Project {
  root: string;
  files: string[];
  refuse: Refuse | undefined;
  generatesCode?: boolean;
}

async function walk(root: string, directory: string, found: string[]): Promise<void> {
  const entries = await readdir(directory, { withFileTypes: true }).catch(() => []);
  for (const entry of entries) {
    const path = join(directory, entry.name);
    if (entry.isDirectory()) {
      if (!SKIPPED.has(entry.name) && !SKIPPED_FIXTURES.has(entry.name)) await walk(root, path, found);
    } else if (entry.isFile()) found.push(relativePosix(root, path));
  }
}

const list = (project: Project, path: string, line: number, reason: string): void =>
  refusalAt(project.refuse, RULE, "java", { path, line }, reason);

function pomBootVersions(contents: string): string[] {
  const pom = parseXml(contents);
  const root = pom && (pom.name === "project" ? pom : child(pom, "project"));
  if (!root) return [];
  const management = child(child(root, "dependencyManagement") ?? root, "dependencies");
  const declared = [child(root, "parent"), ...(management ? children(management, "dependency") : [])];
  return declared.flatMap((element) => {
    if (!element || child(element, "groupId")?.text !== "org.springframework.boot") return [];
    const version = child(element, "version")?.text ?? "";
    const property = /^\$\{(.+)\}$/.exec(version)?.[1];
    const properties = child(root, "properties");
    return [property && properties ? (child(properties, property)?.text ?? version) : version];
  });
}

function gradleBootVersions(contents: string): string[] {
  const pattern = /org\.springframework\.boot(?:['"]\s*\)?\s*version\s*\(?\s*['"]|:spring-boot[\w-]*:)([\w.-]+)/g;
  return [...contents.matchAll(pattern)].map((match) => match[1] ?? "");
}

async function bootMajors(project: Project): Promise<number[]> {
  const majors: number[] = [];
  for (const path of project.files.filter((file) => BUILD_FILES.has(basename(file)))) {
    const source = await readRepositoryText(project.root, path, "build file");
    if ("reason" in source) continue;
    project.generatesCode ||= /grpc|protobuf/i.test(source.text);
    const versions = path.endsWith("pom.xml") ? pomBootVersions(source.text) : gradleBootVersions(source.text);
    majors.push(...versions.map((version) => Number.parseInt(version, 10)).filter(Number.isFinite));
  }
  return majors;
}

function onLine(text: string, line: number, from: string, to: string): Edit | undefined {
  let start = 0;
  for (let current = 1; current < line; current += 1) start = text.indexOf("\n", start) + 1;
  const at = text.indexOf(from, start);
  const end = text.indexOf("\n", start);
  return at === -1 || (end !== -1 && at > end) ? undefined : { start: at, end: at + from.length, replacement: to };
}

function pomDependency(project: Project, text: string, dependency: XmlElement): Edit[] | string | undefined {
  const group = child(dependency, "groupId");
  const artifact = child(dependency, "artifactId");
  if (!group?.text.startsWith("javax.") || !artifact || STAYS.has(group.text)) return undefined;
  const name = `${group.text}:${artifact.text}`;
  const successor = COORDINATES[name];
  if (name === ANNOTATIONS && project.generatesCode) return GENERATED;
  if (!successor) return `\`${name}\` ${NO_SUCCESSOR}`;
  const version = child(dependency, "version");
  if (!version && !successor.managed) return `\`${name}\` declares no version and Spring Boot does not manage one.`;
  if (version?.text.includes("${"))
    return `\`${name}\` takes its version from a property that other artifacts may share.`;
  const [toGroup = "", toArtifact = ""] = successor.to.split(":");
  const edits = [
    onLine(text, group.line, group.text, toGroup),
    onLine(text, artifact.line, artifact.text, toArtifact),
    ...(version ? [onLine(text, version.line, version.text, successor.version)] : []),
  ];
  const complete = edits.filter((edit): edit is Edit => edit !== undefined);
  return complete.length === edits.length ? complete : `\`${name}\` is not written in a form Offing edits.`;
}

function* elements(element: XmlElement): Generator<XmlElement> {
  yield element;
  for (const next of element.children) yield* elements(next);
}

function pomEdits(project: Project, path: string, text: string): Edit[] {
  const pom = parseXml(text);
  if (!pom) {
    if (text.includes("<groupId>javax.")) list(project, path, 1, "The POM could not be parsed.");
    return [];
  }
  const edits: Edit[] = [];
  for (const dependency of elements(pom)) {
    if (dependency.name !== "dependency") continue;
    const moved = pomDependency(project, text, dependency);
    if (typeof moved === "string") list(project, path, child(dependency, "groupId")?.line ?? 1, moved);
    else edits.push(...(moved ?? []));
  }
  return edits;
}

function gradleEdits(project: Project, path: string, text: string): Edit[] {
  const edits: Edit[] = [];
  const state: MaskState = { blockComment: false };
  let offset = 0;
  for (const [index, line] of text.split("\n").entries()) {
    const code = maskCodeLine(line, "java", state);
    for (const match of line.matchAll(/(['"])(javax\.[\w.-]+):([\w.-]+)(?::([^'"]*))?\1/g)) {
      const [, quote = "", group = "", artifact = "", version] = match;
      if (code.charAt(match.index) === " " && line.slice(0, match.index).includes("//")) continue;
      if (STAYS.has(group)) continue;
      const successor = COORDINATES[`${group}:${artifact}`];
      if (`${group}:${artifact}` === ANNOTATIONS && project.generatesCode) {
        list(project, path, index + 1, GENERATED);
        continue;
      }
      if (!successor || version?.includes("$") || (version === undefined && !successor.managed)) {
        list(project, path, index + 1, `\`${group}:${artifact}\` ${NO_SUCCESSOR}`);
        continue;
      }
      const to = version === undefined ? successor.to : `${successor.to}:${successor.version}`;
      const start = offset + match.index;
      edits.push({ start, end: start + match[0].length, replacement: `${quote}${to}${quote}` });
    }
    if (/group\s*[:=]\s*['"]javax\./.test(line)) list(project, path, index + 1, "Map notation is not rewritten.");
    offset += line.length + 1;
  }
  return edits;
}

function qualified(token: Node): Node {
  let node = token;
  while (node.parent && node.parent.startIndex === token.startIndex && /scoped|field_access/.test(node.parent.type)) {
    node = node.parent;
  }
  return node;
}

function javaName(project: Project, path: string, token: Node): Edit | undefined {
  const node = qualified(token);
  const name = node.text.replace(/\s+/g, "");
  if (name === "javax.annotation" && node.parent?.text.endsWith(".*;")) {
    list(project, path, node.startPosition.row + 1, "`javax.annotation.*` mixes moved and unmoved annotations.");
  }
  return MOVED.test(name) ? { start: token.startIndex, end: token.endIndex, replacement: "jakarta" } : undefined;
}

async function javaEdits(project: Project, path: string, text: string): Promise<Edit[]> {
  const tree = await parseSource("java", text);
  if (!tree || tree.rootNode.hasError) {
    tree?.delete();
    list(project, path, 1, "The Java source could not be parsed.");
    return [];
  }
  try {
    const edits: Edit[] = [];
    for (const node of tree.rootNode.descendantsOfType(["identifier", "type_identifier", "string_literal"])) {
      if (!node) continue;
      if (node.type === "string_literal") {
        if (MOVED_ANYWHERE.test(node.text))
          list(project, path, node.startPosition.row + 1, "A string names a `javax` class or property.");
      } else if (node.text === "javax") {
        const edit = javaName(project, path, node);
        if (edit) edits.push(edit);
      }
    }
    return edits;
  } finally {
    tree.delete();
  }
}

function kotlinEdits(project: Project, path: string, text: string): Edit[] {
  const edits: Edit[] = [];
  const state: MaskState = { blockComment: false };
  let offset = 0;
  for (const [index, line] of text.split("\n").entries()) {
    const code = maskCodeLine(line, "kotlin", state);
    const imported = /^(\s*import\s+)(javax\.[\w.]+)/.exec(code);
    if (imported && MOVED.test(imported[2] ?? "")) {
      const start = offset + (imported[1]?.length ?? 0);
      edits.push({ start, end: start + "javax".length, replacement: "jakarta" });
    } else if (MOVED_ANYWHERE.test(line)) {
      list(project, path, index + 1, "A `javax` name outside an import is not rewritten in Kotlin.");
    }
    offset += line.length + 1;
  }
  return edits;
}

async function editsFor(project: Project, path: string, text: string): Promise<Edit[]> {
  if (path.endsWith("pom.xml")) return pomEdits(project, path, text);
  if (BUILD_FILES.has(basename(path))) return gradleEdits(project, path, text);
  if (path.endsWith(".java")) return javaEdits(project, path, text);
  return kotlinEdits(project, path, text);
}

async function listResource(project: Project, path: string): Promise<void> {
  const source = await readRepositoryText(project.root, path);
  if ("reason" in source) return;
  const line = source.text.split("\n").findIndex((text) => MOVED_ANYWHERE.test(text));
  if (line !== -1 || /META-INF\/services\/javax\./.test(path))
    list(project, path, Math.max(line, 0) + 1, "A resource file names a `javax` class; check it by hand.");
}

async function planProject(project: Project): Promise<FilePatch[]> {
  const patches: FilePatch[] = [];
  for (const path of project.files) {
    if (!BUILD_FILES.has(basename(path)) && !/\.(?:java|kts?)$/.test(path)) {
      if (RESOURCE.test(path)) await listResource(project, path);
      continue;
    }
    const source = await readRepositoryText(project.root, path);
    if ("reason" in source || !source.text.includes("javax")) continue;
    const complete = await readRepositoryFile(project.root, path);
    if ("reason" in complete) {
      list(project, path, 1, complete.reason);
      continue;
    }
    const patch = patchFor(path, complete.text, await editsFor(project, path, complete.text));
    if (patch) patches.push(patch);
  }
  return patches;
}

/** Only on Spring Boot 3 or later: on Boot 2 the same edit breaks the build. */
export const javaxJakartaFixer = defineCodemod({
  id: "javax-jakarta",
  rules: [RULE.id],
  async plan(result, refuse) {
    const files: string[] = [];
    await walk(result.root, result.root, files);
    const project = { root: result.root, files: files.sort((left, right) => left.localeCompare(right)), refuse };
    const majors = await bootMajors(project);
    if (!majors.some((major) => major >= 3)) return [];
    if (majors.some((major) => major < 3)) {
      list(
        project,
        project.files.find((file) => BUILD_FILES.has(basename(file))) ?? ".",
        1,
        "The repository builds with both Spring Boot 2 and 3, so no module is moved.",
      );
      return [];
    }
    return planProject(project);
  },
});
