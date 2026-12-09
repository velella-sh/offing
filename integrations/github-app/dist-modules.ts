// The app runs against the compiled CLI in dist/. Load those modules at run time (a computed
// specifier) so tsc does not treat dist declarations as project inputs, which it would then refuse to overwrite.

const distModule = (name: string): Promise<unknown> => import(`../../dist/src/${name}.js`);

export const { CONFIG_FILE_NAME } = (await distModule("config")) as typeof import("../../src/config.ts");
export const { CI_WORKFLOW_FILE } = (await distModule("init")) as typeof import("../../src/init.ts");
export const { ONBOARDING_BADGE_FILE, proposeOnboarding } = (await distModule(
  "onboarding",
)) as typeof import("../../src/onboarding.ts");
