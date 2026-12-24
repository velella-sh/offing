import type { Node } from "../../usage/vendor/tree-sitter/tree-sitter.js";
import { type TreeSitterGrammar, parseSource } from "../../usage/tree-sitter.js";
import type { RuntimeDeclaration } from "./parse-serverless-yml.js";

/**
 * Lambda and Cloud Functions runtimes in AWS CDK and Pulumi programs (TypeScript, JavaScript,
 * Python) and in `serverless.ts`. The source is parsed, never executed: only a string literal or
 * an SDK `Runtime` member is a value, and anything computed is returned as unknown.
 */

export interface CodeRuntimes {
  declarations: RuntimeDeclaration[];
  /** `runtime` values that would need the program to run. */
  unknown: Array<{ reference: string; line: number }>;
}

const CDK_IMPORT = /["'](?:aws-cdk-lib|@aws-cdk\/)|^\s*(?:from|import)\s+aws_cdk\b/m;
const PULUMI_IMPORT = /["']@pulumi\/(?:aws|gcp)\b|^\s*(?:from|import)\s+pulumi_(?:aws|gcp)\b/m;
const MAXIMUM_REFERENCE = 200;

type Sdk = "cdk" | "pulumi" | "serverless";

/** `NODEJS_14_X` → `nodejs14.x`; floating members such as `NODEJS_LATEST` are unknown. */
function cdkRuntime(member: string): string | undefined {
  const match = /^(NODEJS|PYTHON|RUBY|GO|JAVA|DOTNET_CORE|DOTNET|PROVIDED)((?:_[A-Z0-9]+)*)$/.exec(member);
  if (!match || member.endsWith("LATEST")) return undefined;
  const family = (match[1] ?? "").toLowerCase().replace("_", "");
  const parts = (match[2] ?? "").split("_").slice(1);
  const [major, minor] = parts;
  if (family === "provided") return ["provided", ...parts].join(".").toLowerCase();
  if (major === undefined) return family === "nodejs" ? family : undefined;
  if (family === "java")
    return minor === "CORRETTO" ? `java${major}.al2` : [`java${major}`, ...parts.slice(1)].join(".").toLowerCase();
  if (family === "dotnetcore") return `${family}${major}.${minor ?? "0"}`;
  return `${family}${[major, ...(minor === undefined ? [] : [minor.toLowerCase()])].join(".")}`;
}

/** `NodeJS14dX` (TypeScript) and `NODE_JS14D_X` (Python) → `nodejs14.x`. */
function pulumiRuntime(member: string): string | undefined {
  const name = member.replaceAll("_", "").toLowerCase();
  if (name.startsWith("custom")) return name === "customruntime" ? "provided" : name.replace("custom", "provided.");
  if (!/^(?:nodejs|python|ruby|go|java|dotnet|dotnetcore)\d/.test(name)) return undefined;
  return name.replace(/(\d)d(?=[\dx])/, "$1.").replace(/(\d)al(?=\d)/, "$1.al");
}

const lastSegment = (node: Node): string => node.text.slice(node.text.lastIndexOf(".") + 1);

/** The text of a string with no substitution, or undefined for every other expression. */
function stringValue(node: Node): string | undefined {
  if (node.type !== "string" && node.type !== "template_string") return undefined;
  if (node.namedChildren.some((child) => child?.type === "template_substitution" || child?.type === "interpolation"))
    return undefined;
  const match = /^[rubf]*(["'`])(.*)\1$/is.exec(node.text);
  return match?.[2];
}

/** `lambda.Runtime.PYTHON_3_8` or `new lambda.Runtime("python3.8")`: unambiguous wherever it is written. */
function sdkRuntime(node: Node, sdk: Sdk): string | undefined {
  if (node.type === "member_expression" || node.type === "attribute") {
    const owner = node.childForFieldName("object");
    const member = node.childForFieldName("property") ?? node.childForFieldName("attribute");
    if (!owner || !member || lastSegment(owner) !== "Runtime") return undefined;
    return sdk === "pulumi" ? pulumiRuntime(member.text) : cdkRuntime(member.text);
  }
  const callee = node.childForFieldName("constructor") ?? node.childForFieldName("function");
  if (!callee || lastSegment(callee) !== "Runtime") return undefined;
  const first = node.childForFieldName("arguments")?.namedChildren[0];
  return first ? stringValue(first) : undefined;
}

/** `[name, value]` of an object pair, dict pair, keyword argument or shorthand property. */
function property(node: Node): [string, Node] | undefined {
  if (node.type === "shorthand_property_identifier") return [node.text, node];
  const key = node.childForFieldName("key") ?? node.childForFieldName("name");
  const value = node.childForFieldName("value");
  if (!key || !value || (node.type !== "pair" && node.type !== "keyword_argument")) return undefined;
  return [key.text.replace(/^["']|["']$/g, ""), value];
}

/** The properties written directly in an object, a dict or a call's arguments. */
function properties(node: Node): Array<[string, Node]> {
  const holder = node.childForFieldName("arguments") ?? node;
  return holder.namedChildren.flatMap((child) => {
    if (!child) return [];
    if (holder.type === "arguments" && child.type === "object") return properties(child);
    const found = property(child);
    return found ? [found] : [];
  });
}

interface Collector {
  sdk: Sdk;
  result: CodeRuntimes;
  /** Lines already decided by a `Function` call, so the anywhere-rule does not repeat them. */
  seen: Set<number>;
}

function declare(collector: Collector, value: Node, platform: "aws" | "gcp" | undefined): void {
  const line = value.startPosition.row + 1;
  if (collector.seen.has(value.startIndex)) return;
  collector.seen.add(value.startIndex);
  const literal = stringValue(value) ?? sdkRuntime(value, collector.sdk);
  if (literal === undefined) {
    collector.result.unknown.push({ reference: value.text.slice(0, MAXIMUM_REFERENCE), line });
    return;
  }
  collector.result.declarations.push({ value: literal, line, ...(platform ? { platform } : {}) });
}

/** The props of a CDK or Pulumi `...Function` construction, including Cloud Functions' `buildConfig`. */
function readFunction(collector: Collector, node: Node): void {
  const callee = node.childForFieldName("constructor") ?? node.childForFieldName("function");
  if (!callee || !/Function$/.test(lastSegment(callee))) return;
  const platform = callee.text.includes("cloudfunctions") ? "gcp" : "aws";
  for (const [name, value] of properties(node)) {
    if (name === "runtime") declare(collector, value, platform);
    if (name !== "buildConfig" && name !== "build_config") continue;
    for (const [inner, runtime] of properties(value)) if (inner === "runtime") declare(collector, runtime, platform);
  }
}

/** True for `provider.runtime` and `functions.<name>.runtime`. */
function isServerlessRuntime(pair: Node): boolean {
  const owner = pair.parent?.parent;
  if (!owner || owner.type !== "pair") return false;
  const name = property(owner)?.[0];
  const outer = owner.parent?.parent;
  return name === "provider" || (outer?.type === "pair" && property(outer)?.[0] === "functions");
}

function visit(collector: Collector, node: Node): void {
  const found = property(node);
  if (collector.sdk === "serverless") {
    if (found?.[0] === "runtime" && isServerlessRuntime(node)) declare(collector, found[1], undefined);
    return;
  }
  if (node.type === "new_expression" || node.type === "call") readFunction(collector, node);
  if (found?.[0] === "runtime" && sdkRuntime(found[1], collector.sdk) !== undefined)
    declare(collector, found[1], "aws");
}

function sdkOf(fileName: string, contents: string): Sdk | undefined {
  if (fileName === "serverless.ts") return "serverless";
  if (PULUMI_IMPORT.test(contents)) return "pulumi";
  return CDK_IMPORT.test(contents) ? "cdk" : undefined;
}

function grammarOf(fileName: string): TreeSitterGrammar {
  if (fileName.endsWith(".py")) return "python";
  return fileName.endsWith("ts") ? "typescript" : "javascript";
}

/** Parse one source file; a file that imports neither CDK nor Pulumi is not parsed at all. */
export async function parseCode(fileName: string, contents: string): Promise<CodeRuntimes> {
  const result: CodeRuntimes = { declarations: [], unknown: [] };
  const sdk = sdkOf(fileName.toLowerCase(), contents);
  if (!sdk) return result;
  const tree = await parseSource(grammarOf(fileName.toLowerCase()), contents);
  if (!tree) return result;
  try {
    if (tree.rootNode.hasError) return result;
    const collector: Collector = { sdk, result, seen: new Set() };
    // Document order, so a `Function` call is read before the pairs inside it.
    const pending: Node[] = [tree.rootNode];
    for (let node = pending.pop(); node; node = pending.pop()) {
      visit(collector, node);
      for (let index = node.namedChildren.length - 1; index >= 0; index--) {
        const child = node.namedChildren[index];
        if (child) pending.push(child);
      }
    }
    return result;
  } finally {
    tree.delete();
  }
}
