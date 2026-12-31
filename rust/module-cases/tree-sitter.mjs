import { readFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

const repositoryRoot = fileURLToPath(new URL("../../", import.meta.url));

export async function run(input, importOriginal) {
  const { parseSource, loadQuery } = await importOriginal("usage/tree-sitter.js");
  const source =
    typeof input.source === "string"
      ? input.source
      : readFileSync(join(repositoryRoot, input.path), "utf8");
  const tree = await parseSource(input.grammar, source);
  if (!tree) return undefined;
  try {
    const query = await loadQuery(input.grammar, ...input.names);
    const matches = query.matches(tree.rootNode).map((match) => ({
      pattern: match.patternIndex,
      captures: match.captures.map((item) => ({
        name: item.name,
        kind: item.node.type,
        text: item.node.text,
        range: [item.node.startIndex, item.node.endIndex],
      })),
    }));
    return { error: tree.rootNode.hasError, matches };
  } finally {
    tree.delete();
  }
}
