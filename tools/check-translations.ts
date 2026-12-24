// Reports translations under docs/i18n/ that no longer match their English source. Uses only Node built-ins,
// so CI can run it without installing anything.
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

export const LANGUAGES = ["es", "fa", "ja", "pt", "zh"];
export const SOURCES = { "README.md": "README.md", "QUICKSTART.md": "docs/QUICKSTART.md" };

/** The release tooling rewrites the Action pin in the sources and the READMEs, so it does not count as a change. */
export function sourceHash(text: string): string {
  const stable = text.replaceAll("\r\n", "\n").replace(/(velella-sh\/offing@v)\d+\.\d+\.\d+/g, "$1X");
  return createHash("sha256").update(stable).digest("hex");
}

export function staleTranslations(root: string): string[] {
  const problems: string[] = [];
  for (const [name, source] of Object.entries(SOURCES)) {
    const expected = sourceHash(readFileSync(join(root, source), "utf8"));
    for (const language of LANGUAGES) {
      const file = `docs/i18n/${language}/${name}`;
      let text: string;
      try {
        text = readFileSync(join(root, file), "utf8");
      } catch {
        problems.push(`${file}: missing translation of ${source} (source_sha256: ${expected})`);
        continue;
      }
      const recorded = /^---\r?\n(?:(?!---)[^\n]*\n)*?source_sha256: ([0-9a-f]{64})\r?\n/.exec(text)?.[1];
      if (recorded !== expected) {
        problems.push(`${file}: stale, ${source} changed. Update the translation, then set source_sha256: ${expected}`);
      }
    }
  }
  return problems;
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  const problems = staleTranslations(process.cwd());
  for (const problem of problems) console.error(problem);
  if (problems.length > 0) process.exitCode = 1;
  else console.log("Every translation matches its English source.");
}
