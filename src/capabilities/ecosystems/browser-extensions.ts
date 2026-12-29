import type { ManifestEcosystem } from "../schema.js";

const browserExtensions: ManifestEcosystem = {
  id: "browser-extensions",
  status: "supported",
  maturity: "experimental",
  detectorIds: ["browser-extensions"],
};

export default browserExtensions;
