/** Deterministic repository shapes for the parity test and the benchmark: a base commit and one change. */
export const checkout = "actions/checkout@v4";

const workflow = (step: string) =>
  `on: pull_request\njobs:\n  build:\n    runs-on: ubuntu-latest\n    steps:\n      - uses: ${step}\n`;
const composite = (step: string) => `runs:\n  using: composite\n  steps:\n    - uses: ${step}\n`;

export function baseFiles(sources: number, workflows: number): Record<string, string> {
  return {
    ".github/workflows/ci.yml": workflow("./.github/actions/setup"),
    ".github/workflows/call.yml": "on: pull_request\njobs:\n  call:\n    uses: ./.github/workflows/shared.yml\n",
    ".github/workflows/shared.yml": workflow(checkout).replace("pull_request", "workflow_call"),
    ".github/actions/setup/action.yml": composite(checkout),
    ...Object.fromEntries(
      Array.from({ length: workflows }, (_, index) => [`.github/workflows/job-${index}.yml`, workflow(checkout)]),
    ),
    "package.json": JSON.stringify({ name: "fixture", engines: { node: ">=16" } }),
    ...Object.fromEntries(
      Array.from({ length: sources }, (_, index) => [`src/module-${index}.js`, `export const value = ${index};\n`]),
    ),
  };
}

export const changes: Record<string, Record<string, string>> = {
  local: { ".github/workflows/job-0.yml": workflow("actions/checkout@v2") },
  "shared-workflow": {
    ".github/workflows/shared.yml": workflow("actions/upload-artifact@v2").replace("pull_request", "workflow_call"),
  },
  composite: { ".github/actions/setup/action.yml": composite("actions/setup-node@v1") },
  unrelated: { "src/module-0.js": "export const value = -1;\n" },
};
