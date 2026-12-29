/**
 * Pure reader for the core requirement of a Drupal extension: `core_version_requirement` or `core: 8.x` in
 * `*.info.yml`, and `core = 7.x` in a Drupal 6 or 7 `*.info`. The `php` key is a minimum version, so it is not read.
 */

const MAXIMUM_INPUT_BYTES = 1024 * 1024;
const REQUIREMENT = /^core_version_requirement\s*:\s*(["']?)([^"'#]+)\1\s*(?:#.*)?$/;
const CORE = /^core\s*[:=]\s*(["']?)(\d{1,2}\.x)\1\s*(?:[#;].*)?$/;

export function parseDrupalInfo(contents: string): { value: string; line: number } | undefined {
  if (Buffer.byteLength(contents, "utf8") > MAXIMUM_INPUT_BYTES) return undefined;
  let core: { value: string; line: number } | undefined;
  for (const [index, text] of contents.split(/\r?\n/).entries()) {
    const requirement = REQUIREMENT.exec(text)?.[2]?.trim();
    // Drupal reads `core_version_requirement` when a file declares both.
    if (requirement) return { value: requirement, line: index + 1 };
    const legacy = CORE.exec(text)?.[2];
    if (legacy) core = { value: legacy, line: index + 1 };
  }
  return core;
}
