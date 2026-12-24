import { collectPyprojectDependencies } from "../../../detectors/python/parse-pyproject.js";
import { scriptBlock, scriptToml } from "../../../detectors/python/script-block.js";
import { normalizePackageName, parseRequirement, parseTomlDocument } from "../../../detectors/python/shared.js";
import type { DirectDependency } from "../../../detectors/python/types.js";
import { applyEdits, type Edit } from "../shared/edits.js";
import { pythonRange } from "./ranges.js";

function requirementRename(value: string, from: string, to: string, vers: string): string | undefined {
  const match = /^([ \t]*)([\w.-]+)([ \t]*)([^;#]*?)([ \t]*(?:[;#].*)?)$/.exec(value);
  if (!match?.[2] || normalizePackageName(match[2]) !== from) return undefined;
  const next = pythonRange(match[4] ?? "", vers);
  return next ? `${match[1]}${to}${match[3]}${next}${match[5]}` : undefined;
}

const styleRefusal = "The successor version range cannot be represented in the existing Python version style.";

export function requirementsManifestEdit(source: string, from: string, to: string, vers: string): Edit[] | string {
  if (
    /^[ \t]*(?:#.*(?:pip-compile|auto.generated)|-(?:[rc][ \t]|-(?:requirement|constraint)\b))|--hash\b|\\\r?$/im.test(
      source,
    )
  ) {
    return "The requirements file uses pip-generated, included, constrained, or hashed dependencies.";
  }
  const lines = [...source.matchAll(/[^\r\n]+/g)];
  const named = (line: string) => parseRequirement(line)?.name;
  if (lines.some(([line]) => named(line) === to)) return "The successor is already declared.";
  const originals = lines.filter(([line]) => named(line) === from);
  const old = originals[0];
  if (originals.length !== 1 || !old) return "The old package does not have one unambiguous requirements declaration.";
  const replacement = requirementRename(old[0], from, to, vers);
  return replacement ? [{ start: old.index, end: old.index + old[0].length, replacement }] : styleRefusal;
}

function dependencies(source: string): Map<string, DirectDependency> | undefined {
  const document = parseTomlDocument(source);
  if (!document) return undefined;
  const found = new Map<string, DirectDependency>();
  collectPyprojectDependencies("pyproject.toml", source, document, found, new Map());
  return found;
}

function projectCandidates(source: string, from: string, to: string, vers: string): Edit[] {
  return [...source.matchAll(/"([^"\r\n]*)"|'([^'\r\n]*)'/g)].flatMap((token) => {
    const value = token[1] ?? token[2] ?? "";
    const replacement = requirementRename(value, from, to, vers);
    return replacement ? [{ start: token.index + 1, end: token.index + token[0].length - 1, replacement }] : [];
  });
}

function poetryCandidates(source: string, from: string, to: string, vers: string): Edit[] {
  const property = /^([ \t]*)(["']?)([\w.-]+)\2([ \t]*=[ \t]*)(["'])([^"'\r\n]*)\5[ \t]*(?:#.*)?\r?$/gm;
  return [...source.matchAll(property)].flatMap((match) => {
    const [, indent, keyQuote, name, equals, quote, version] = match;
    if (!name || normalizePackageName(name) !== from) return [];
    const next = pythonRange(version ?? "", vers, true);
    if (!next) return [];
    return [
      {
        start: match.index,
        end: match.index + `${indent}${keyQuote}${name}${keyQuote}${equals}${quote}${version}`.length,
        replacement: `${indent}${keyQuote}${to}${keyQuote}${equals}${quote}${next}`,
      },
    ];
  });
}

export function pyprojectManifestEdit(source: string, from: string, to: string, vers: string): Edit[] | string {
  const before = dependencies(source);
  if (!before?.has(from)) return "The pyproject.toml package declaration is missing or invalid.";
  if (before.has(to)) return "The successor is already declared.";
  const candidates = [...projectCandidates(source, from, to, vers), ...poetryCandidates(source, from, to, vers)];
  const verified = candidates.filter((edit) => {
    const after = dependencies(applyEdits(source, [edit]));
    return after?.has(to) && !after.has(from) && after.size === before.size;
  });
  return verified.length === 1 ? verified : styleRefusal;
}

function scriptDependencies(source: string): Map<string, DirectDependency> | undefined {
  const block = scriptBlock(source);
  const project = block && parseTomlDocument(scriptToml(block));
  if (!project) return undefined;
  const found = new Map<string, DirectDependency>();
  collectPyprojectDependencies("script.py", scriptToml(block), { project }, found, new Map());
  return found;
}

/** The same swap inside a PEP 723 block, leaving every string outside it alone. */
export function scriptManifestEdit(source: string, from: string, to: string, vers: string): Edit[] | string {
  const before = scriptDependencies(source);
  if (!before?.has(from)) return "The script metadata does not declare the package.";
  if (before.has(to)) return "The successor is already declared.";
  const rows = new Set(scriptBlock(source)?.map(({ index }) => index));
  const verified = projectCandidates(source, from, to, vers).filter((edit) => {
    if (!rows.has(source.slice(0, edit.start).split("\n").length - 1)) return false;
    const after = scriptDependencies(applyEdits(source, [edit]));
    return after?.has(to) && !after.has(from) && after.size === before.size;
  });
  return verified.length === 1 ? verified : styleRefusal;
}
