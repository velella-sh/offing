import type { ManifestEcosystem } from "../schema.js";

const nixBazel: ManifestEcosystem = {
  id: "nix-bazel",
  status: "supported",
  maturity: "experimental",
  detectorIds: ["nix-bazel"],
};

export default nixBazel;
