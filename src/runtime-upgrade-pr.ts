import { rescueCheckout } from "./actions-rescue.js";
import type { RescueAccess, RescueOutcome } from "./actions-rescue.js";
import { planRuntimeUpgrade, type UpgradeRuntime } from "./fix/runtime-upgrade.js";

/** `offing fix --runtime <name> --pr`: opens or updates the one upgrade pull request of a checkout. */
export function upgradeCheckout(
  root: string,
  repository: string,
  runtime: UpgradeRuntime,
  access: RescueAccess,
): Promise<RescueOutcome> {
  return rescueCheckout(root, repository, access, {
    branch: `offing/runtime-${runtime}`,
    title: `Offing: upgrade the ${runtime} runtime`,
    plan: (result) => planRuntimeUpgrade(result.root, runtime, result.asOf ?? result.scannedAt.slice(0, 10)),
  });
}
