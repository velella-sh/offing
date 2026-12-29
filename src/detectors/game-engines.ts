import { containingRule } from "../version-ceiling.js";
import { declarationDetector } from "./declaration-detector.js";
import { parseGodotProject } from "./game-engines/parse-godot.js";

/**
 * Game engine lifecycle detector: the Godot minor line a `project.godot` records, against the Godot rules in
 * `registry/infrastructure.json`. The engine is never run.
 */
export const gameEnginesDetector = declarationDetector("game-engines", [
  {
    name: "project.godot",
    purl: "pkg:github/godotengine/godot",
    parse: parseGodotProject,
    judge: (rules, value) => containingRule(rules, `${value}.0`),
    declares: (value) => `was saved with Godot ${value}`,
  },
]);
