import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";

type GuideCommands = ReadonlyMap<string, ReadonlySet<string>>;

/** Read the commands as documentation data. The packed consumer script supplies the executed arguments. */
export function readLaunchGuideCommands(docs: string): GuideCommands {
  const commands = new Map<string, Set<string>>();
  for (const section of ["guides", "launch"]) {
    const directory = join(docs, section);
    const files = readdirSync(directory, { withFileTypes: true })
      .filter((entry) => entry.isFile() && entry.name.endsWith(".md"))
      .map((entry) => entry.name)
      .sort();
    for (const name of files) {
      const source = `${section}/${name}`;
      const text = readFileSync(join(directory, name), "utf8");
      for (const [, , language, snippet] of text.matchAll(/^(`{3,})([^\r\n]*)\r?\n([\s\S]*?)^\1`*[ \t]*\r?$/gmu)) {
        if (!/^(?:bash|sh|shell)$/u.test(language?.trim() ?? "")) continue;
        const lines = (snippet ?? "").replace(/[ \t]*\\[ \t]*\r?\n[ \t]*/gu, " ").split(/\r?\n/u);
        for (const line of lines.map((value) => value.trim())) {
          if (!line || line.startsWith("#")) continue;
          const sources = commands.get(line) ?? new Set<string>();
          sources.add(source);
          commands.set(line, sources);
        }
      }
    }
  }
  return commands;
}

export function unaccountedLaunchGuideCommands(
  documented: GuideCommands,
  exercised: ReadonlySet<string>,
  skipped: ReadonlyMap<string, string>,
): string[] {
  return [...documented].flatMap(([command, sources]) =>
    exercised.has(command) || skipped.has(command) ? [] : [`${[...sources].join(", ")}: ${command}`],
  );
}
