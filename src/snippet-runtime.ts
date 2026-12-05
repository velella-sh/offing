import { posix } from "node:path";

import type { RegistryV2Rule } from "@velella/ebb/registry";
import { parseVers, versContains } from "@velella/ebb/vers/index";

import { targetVersion } from "./detectors/dotnet/index.js";
import { parseMsbuild } from "./detectors/dotnet/parse-msbuild.js";
import { parseGoMod } from "./detectors/go/parse-go-mod.js";
import { jdkRuleVersion } from "./detectors/java/jdk-version.js";
import { parseGradle } from "./detectors/java/parse-gradle.js";
import type { SourceLanguage } from "./domain.js";

export interface SnippetProjectFile {
  path: string;
  content: string;
}

interface TargetDeclaration {
  declared: string;
  version: string;
  line: number;
}

export interface SnippetRuntime {
  removalVersion?: string;
  targets: Array<TargetDeclaration & { path: string; applies: boolean }>;
}

function goTarget(content: string): TargetDeclaration[] {
  const declarations = parseGoMod(content).filter(({ kind }) => kind === "go");
  const [target] = declarations;
  return target && declarations.length === 1
    ? [{ declared: target.value, version: target.value, line: target.line }]
    : [];
}

function javaTarget(content: string): TargetDeclaration[] {
  const toolchains = parseGradle(content).filter(
    (item) => (item.kind === "jdk" || item.kind === "dynamic") && item.role === "toolchain",
  );
  const [target] = toolchains;
  return target?.kind === "jdk" && toolchains.length === 1
    ? [{ declared: target.value, version: jdkRuleVersion(target.major), line: target.line }]
    : [];
}

const runtimePurls = { go: "pkg:generic/golang", java: "pkg:generic/java", dotnet: "pkg:generic/dotnet" } as const;
export type RuntimeRegistry = keyof typeof runtimePurls;

/** Match only an explicitly supplied project file to the language of the proposed source. */
export function snippetTargetDeclarations(language: SourceLanguage, file: SnippetProjectFile) {
  const name = posix.basename(file.path.replaceAll("\\", "/"));
  if (language === "go" && name === "go.mod") return goTarget(file.content);
  if (language === "java" && (name === "build.gradle" || name === "build.gradle.kts")) return javaTarget(file.content);
  if (language !== "csharp" || !name.toLowerCase().endsWith(".csproj")) return [];
  return parseMsbuild(file.content).targets.flatMap(({ value, line }) => {
    const target = targetVersion(value);
    return target.kind === "version" ? [{ declared: value, version: target.version, line }] : [];
  });
}

export function snippetRuntime(
  registry: RuntimeRegistry,
  rule: RegistryV2Rule,
  path: string,
  declarations: readonly TargetDeclaration[],
): SnippetRuntime | undefined {
  if (!declarations.length || rule.purl !== runtimePurls[registry]) return undefined;
  const range = parseVers(rule.vers);
  const [bound] = range.constraints;
  const removalVersion =
    rule.event === "removed" && range.constraints.length === 1 && bound?.comparator === ">="
      ? bound.version
      : undefined;
  const targets = declarations.flatMap((declaration) => {
    try {
      return [{ ...declaration, path, applies: versContains(range, declaration.version) }];
    } catch {
      return [];
    }
  });
  if (targets.length) return { targets, ...(removalVersion === undefined ? {} : { removalVersion }) };
  return undefined;
}
