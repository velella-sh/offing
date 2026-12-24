/** One line of a PEP 723 `script` block: its 0-based index, the `#` prefix and the TOML after it. */
export interface ScriptLine {
  index: number;
  prefix: string;
  toml: string;
}

/**
 * The lines of the file's PEP 723 `script` block. Undefined when there is none, or when there are several,
 * which the specification makes an error.
 */
export function scriptBlock(source: string): ScriptLine[] | undefined {
  const lines = source.split("\n").map((line) => line.replace(/\r$/, ""));
  const blocks: ScriptLine[][] = [];
  for (let start = 0; start < lines.length; start++) {
    if (lines[start] !== "# /// script") continue;
    let end = -1;
    let next = start + 1;
    // The closing line is the last `# ///` of the unbroken comment run.
    for (; next < lines.length && /^#(?: |$)/.test(lines[next] ?? ""); next++) {
      if (lines[next] === "# ///") end = next;
    }
    if (end === -1) continue;
    blocks.push(
      lines.slice(start + 1, end).map((line, offset) => {
        const prefix = line.startsWith("# ") ? "# " : "#";
        return { index: start + 1 + offset, prefix, toml: line.slice(prefix.length) };
      }),
    );
    start = end;
  }
  return blocks.length === 1 ? blocks[0] : undefined;
}

/** The block's TOML with every other line blank, so line numbers in it are line numbers in the script. */
export function scriptToml(block: readonly ScriptLine[]): string {
  const lines: string[] = [];
  for (const { index, toml } of block) lines[index] = toml;
  return Array.from(lines, (line) => line ?? "").join("\n");
}
