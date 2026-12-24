/** A Kubernetes version as `--kube-version`, the Action and `.offing.json` take it. */

/** `[major, minor]`; removals happen in minor releases, so a patch number never matters. */
export type Release = readonly [number, number];

export function parseKubeVersion(value: string): Release | undefined {
  const match = /^v?(\d{1,3})\.(\d{1,3})(?:\.\d{1,6})?(?:[-+][0-9A-Za-z.+-]*)?$/.exec(value.trim());
  return match ? [Number(match[1]), Number(match[2])] : undefined;
}
