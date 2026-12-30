/**
 * Pure readers for what a WordPress project declares: the `Requires PHP` and `Tested up to` headers of a plugin's
 * main file or `readme.txt`, and `$wp_version` in core's `wp-includes/version.php`. No PHP is run.
 */

const MAXIMUM_INPUT_BYTES = 1024 * 1024;
/** WordPress reads file headers from the first 8 KiB only. */
const HEADER_BYTES = 8 * 1024;
const HEADER = /^[\s*#/@]*(Requires PHP|Tested up to)\s*:\s*(\d+\.\d+(?:\.\d+)?)\s*$/i;
const CORE_VERSION = /^\s*\$wp_version\s*=\s*(["'])(\d+\.\d+(?:\.\d+)?)(?:-[\w.-]+)?\1\s*;/;

export interface WordPressDeclaration {
  kind: "requires-php" | "tested-up-to" | "core";
  value: string;
  line: number;
}

function headers(contents: string): WordPressDeclaration[] {
  const found: WordPressDeclaration[] = [];
  for (const [index, line] of contents.slice(0, HEADER_BYTES).split(/\r?\n/).entries()) {
    const match = HEADER.exec(line);
    if (match?.[1] && match[2])
      found.push({
        kind: match[1].toLowerCase() === "requires php" ? "requires-php" : "tested-up-to",
        value: match[2],
        line: index + 1,
      });
  }
  return found;
}

/** A `readme.txt` counts only in the WordPress format, which opens with `=== Name ===`. */
export function parseWordPressReadme(contents: string): WordPressDeclaration[] {
  return /^\uFEFF?\s*===.+===/.test(contents.slice(0, HEADER_BYTES)) ? headers(contents) : [];
}

export function parseWordPressPlugin(contents: string): WordPressDeclaration[] {
  return /^[\s*#/@]*Plugin Name\s*:/im.test(contents.slice(0, HEADER_BYTES)) ? headers(contents) : [];
}

export function parseWordPressVersion(contents: string): WordPressDeclaration[] {
  if (Buffer.byteLength(contents, "utf8") > MAXIMUM_INPUT_BYTES) return [];
  for (const [index, line] of contents.split(/\r?\n/).entries()) {
    const value = CORE_VERSION.exec(line)?.[2];
    if (value !== undefined) return [{ kind: "core", value, line: index + 1 }];
  }
  return [];
}
