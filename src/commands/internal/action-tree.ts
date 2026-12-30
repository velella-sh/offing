import { findIncompatibilities } from "../../compat-check/evaluate.js";
import type { ScanResult } from "../../domain.js";
import { githubFleetToken } from "../../fleet/remote.js";
import { scanWithActionTree, scanWithBuiltIns } from "../../scan-builtins.js";
import type { Gated, Prepared } from "../types.js";

/** Why `--action-tree` cannot run with these arguments, or `undefined`. */
export function actionTreeRejection(state: Prepared): string | undefined {
  if (!state.args.includes("--action-tree")) return undefined;
  if (state.command !== "scan") return "--action-tree is only available for the scan command.";
  const other = state.demo || ["--image", "--sbom", "--all"].some((flag) => state.args.includes(flag));
  return other || state.positional.length > 1 ? "--action-tree scans one repository." : undefined;
}

/** The scan of a checkout: offline, unless `--action-tree` asks for the actions that actions use. */
export async function scanCheckout(state: Gated): Promise<ScanResult> {
  const { args, pathArgument, noCache } = state;
  const result = args.includes("--action-tree")
    ? await scanWithActionTree(pathArgument, { token: await githubFleetToken(), noCache })
    : await scanWithBuiltIns(pathArgument, { noCache });
  return withIncompatibilities(state, result);
}

/** A selector or `--package` narrows the report to part of the repository, so whole-repository pairs are left out. */
async function withIncompatibilities(state: Gated, result: ScanResult): Promise<ScanResult> {
  if (state.command !== "scan" || state.selection || state.args.includes("--package")) return result;
  const incompatibilities = await findIncompatibilities(result.root);
  return incompatibilities.length > 0 ? { ...result, incompatibilities } : result;
}
