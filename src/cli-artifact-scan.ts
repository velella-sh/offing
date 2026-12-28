import type { Gated } from "./commands/types.js";

type ArtifactFlag = "--image" | "--sbom";

export function artifactFlag(state: Gated): ArtifactFlag | undefined {
  if (state.args.includes("--image")) return "--image";
  if (state.args.includes("--sbom")) return "--sbom";
}

export function artifactScanProblem(state: Gated, flag: ArtifactFlag): string | undefined {
  const input = state.optionValue(flag);
  if (state.command !== "scan" || !input || input.startsWith("--") || state.optionValues(flag).length !== 1) {
    const expected =
      flag === "--image" ? "<image:ref|archive.tar> with exactly one image" : "<file|-> with exactly one SBOM";
    return `Use offing scan ${flag} ${expected}.`;
  }
  const unsupported = [
    "--demo",
    "--all",
    "--by-owner",
    "--package",
    "--write-status",
    "--interactive",
    "--why-red",
    ...(flag === "--image" ? ["--sbom"] : []),
  ];
  if (state.positional.length > 0 || unsupported.some((option) => state.args.includes(option))) {
    return `${flag} cannot be combined with repository operands, ${unsupported.join(", ")}.`;
  }
}
