import { member, readJsonLines, type JsonNode } from "../json-lines.js";

/**
 * Pure, bounded parsers for the nixpkgs channel a `flake.lock` pins and the Bazel version a repository declares.
 * Nothing is evaluated and neither Nix nor Bazel is run. Unsupported forms yield nothing:
 *
 *   - `flake.lock`: a nixpkgs input with no channel ref (`nixos-unstable`, a bare commit, the default branch),
 *     and nixpkgs that only a dependency uses;
 *   - `.bazelversion`: `latest`, `last_green`, release candidates, and forks;
 *   - `MODULE.bazel`: a `bazel_compatibility` with no upper bound, which allows every later Bazel release.
 */

export const MAXIMUM_INPUT_BYTES = 1024 * 1024;

export interface NixBazelDeclaration {
  /** The nixpkgs channel (`24.11`) or the Bazel version (`7.4.1`; only the major for a compatibility bound). */
  value: string;
  /** The 1-based line of the declaration, so findings point at the exact place. */
  line: number;
}

const CHANNEL = /^(?:refs\/heads\/)?(?:nixos|nixpkgs|release)-(\d{2}\.\d{2})(?:-(?:small|darwin|aarch64))?$/;
const CHANNEL_URL = /^https:\/\/(?:channels\.)?nixos\.org\/(?:channels\/)?(?:nixos|nixpkgs)-(\d{2}\.\d{2})[-/]/;
const NIXPKGS_GIT = /github\.com[/:]nixos\/nixpkgs(?:\.git)?\/?$/i;

function text(node: JsonNode | undefined, key: string): string | undefined {
  const value = member(node, key)?.value;
  return value?.kind === "string" ? value.value : undefined;
}

/** The node name an input leads to; a `follows` input is a path of input names starting at the root. */
function resolveInput(nodes: JsonNode | undefined, root: string, input: JsonNode, depth: number): string | undefined {
  if (input.kind === "string") return input.value;
  if (input.kind !== "array" || depth > 8) return undefined;
  let name: string | undefined = root;
  for (const step of input.items) {
    if (step.kind !== "string" || name === undefined) return undefined;
    const next: JsonNode | undefined = member(member(member(nodes, name)?.value, "inputs")?.value, step.value)?.value;
    name = next && resolveInput(nodes, root, next, depth + 1);
  }
  return name;
}

function channelOf(original: JsonNode | undefined): NixBazelDeclaration | undefined {
  const type = text(original, "type");
  const isNixpkgs =
    (type === "github" &&
      text(original, "owner")?.toLowerCase() === "nixos" &&
      text(original, "repo")?.toLowerCase() === "nixpkgs") ||
    (type === "indirect" && text(original, "id") === "nixpkgs") ||
    (type === "git" && NIXPKGS_GIT.test(text(original, "url") ?? ""));
  const key = isNixpkgs ? "ref" : "url";
  const channel = (isNixpkgs ? CHANNEL : CHANNEL_URL).exec(text(original, key) ?? "")?.[1];
  const line = member(original, key)?.value.line;
  return channel !== undefined && line !== undefined ? { value: channel, line } : undefined;
}

/** The channels of the nixpkgs inputs the root flake itself declares. */
export function parseFlakeLock(contents: string): NixBazelDeclaration[] {
  const lock = readJsonLines(contents, { comments: false });
  const nodes = member(lock, "nodes")?.value;
  const root = text(lock, "root") ?? "root";
  const inputs = member(member(nodes, root)?.value, "inputs")?.value;
  if (inputs?.kind !== "object") return [];
  const names = new Set(inputs.members.map(({ value }) => resolveInput(nodes, root, value, 0)));
  return [...names].flatMap((name) => {
    const node = name === undefined ? undefined : member(nodes, name)?.value;
    return channelOf(member(node, "original")?.value) ?? [];
  });
}

/** Bazelisk reads the first line of `.bazelversion`. */
export function parseBazelVersion(contents: string): NixBazelDeclaration[] {
  if (Buffer.byteLength(contents, "utf8") > MAXIMUM_INPUT_BYTES) return [];
  const first = (contents.split("\n", 1)[0] ?? "").trim();
  return /^\d+\.(?:\d+|[x*])(?:\.(?:\d+|[x*]))?$/.test(first) ? [{ value: first.replace(/[x*]/g, "0"), line: 1 }] : [];
}

/** The newest Bazel major that the upper bound of `module(bazel_compatibility = [...])` still allows. */
export function parseModuleBazel(contents: string): NixBazelDeclaration[] {
  if (Buffer.byteLength(contents, "utf8") > MAXIMUM_INPUT_BYTES) return [];
  // Drop comments but keep strings and newlines, so line numbers stay exact.
  const code = contents.replace(/("(?:[^"\\\n]|\\.)*"|'(?:[^'\\\n]|\\.)*')|#.*/g, "$1");
  const list = /\bbazel_compatibility\s*=\s*\[([^\]]*)\]/.exec(code);
  if (!list) return [];
  const bounds = [...(list[1] ?? "").matchAll(/["'](<=?)(\d+)\.(\d+)\.(\d+)["']/g)].map(
    ([, operator, major, minor, patch]) =>
      operator === "<" && Number(minor) === 0 && Number(patch) === 0 ? Number(major) - 1 : Number(major),
  );
  if (bounds.length === 0) return [];
  return [{ value: `${Math.min(...bounds)}.0.0`, line: code.slice(0, list.index).split("\n").length }];
}
