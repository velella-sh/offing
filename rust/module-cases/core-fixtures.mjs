import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

const repositoryRoot = fileURLToPath(new URL("../../", import.meta.url));
const read = (relative) => readFileSync(join(repositoryRoot, relative), "utf8");

export async function run(input, importOriginal) {
  const source = read(input.path);
  switch (input.op) {
    case "jsonc.hash": {
      const { stripJsonc } = await importOriginal("jsonc.js");
      const stripped = stripJsonc(source);
      return {
        sha256: createHash("sha256").update(stripped, "utf8").digest("hex"),
        length: stripped.length,
      };
    }
    case "tomlLines": {
      const { readTomlLines } = await importOriginal("detectors/rust/toml-lines.js");
      return readTomlLines(source) ?? undefined;
    }
    case "mise": {
      const { parseMisePins } = await importOriginal("version-files/mise.js");
      return parseMisePins(source);
    }
    default:
      throw new Error(`unknown fixture adapter op: ${input.op}`);
  }
}
