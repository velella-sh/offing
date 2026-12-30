import { containingRule } from "../version-ceiling.js";
import { declarationDetector } from "./declaration-detector.js";
import { parseGodotProject } from "./game-engines/parse-godot.js";
import { parseUnityVersion } from "./game-engines/parse-unity.js";

/**
 * Game engine lifecycle detector: the Godot minor line a `project.godot` records and the Unity editor version in
 * `ProjectVersion.txt`, against the rules in `registry/infrastructure.json`. No engine is run.
 */
export const gameEnginesDetector = declarationDetector("game-engines", [
  {
    name: "project.godot",
    purl: "pkg:github/godotengine/godot",
    parse: parseGodotProject,
    judge: (rules, value) => containingRule(rules, `${value}.0`),
    declares: (value) => `was saved with Godot ${value}`,
  },
  {
    name: "ProjectVersion.txt",
    // Ebb names the Unity editor by its Chocolatey package.
    purl: "pkg:chocolatey/unity",
    parse: parseUnityVersion,
    judge: containingRule,
    declares: (value) => `was saved with Unity ${value}`,
  },
]);
