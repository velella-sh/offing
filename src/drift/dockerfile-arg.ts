/** A Dockerfile `ARG` default that names the runtime image of a later `FROM`. */
export interface ArgImage {
  /** 1-based line of the `ARG`. */
  line: number;
  /** The default as written: a tag such as `18-alpine`, or a whole reference such as `node:18`. */
  value: string;
}

const ARG = /^\s*ARG\s+([A-Za-z_]\w*)=(["']?)([^"'\s]+)\2\s*$/i;
const FROM = /^\s*FROM\s+(?:--\S+\s+)*(\S+)/i;

/**
 * The `ARG` defaults that a `FROM` of one of `images` takes its tag from (`FROM node:${NODE_VERSION}-alpine`), or
 * takes whole (`FROM ${BASE_IMAGE}` with `ARG BASE_IMAGE=node:18`). An `ARG` no runtime image uses is not a pin.
 */
export function argImages(contents: string, images: readonly string[]): ArgImage[] {
  const defaults = new Map<string, ArgImage>();
  const found = new Map<number, ArgImage>();
  const named = new RegExp(`^(?:docker\\.io/)?(?:library/)?(?:${images.join("|")})(?::(.*))?$`);
  for (const [index, line] of contents.split(/\r?\n/).entries()) {
    const [, name, , value] = ARG.exec(line) ?? [];
    if (name !== undefined && value !== undefined) defaults.set(name, { line: index + 1, value });
    const reference = FROM.exec(line)?.[1];
    if (reference === undefined) continue;
    const whole = /^\$\{?([A-Za-z_]\w*)\}?$/.exec(reference)?.[1];
    if (whole !== undefined) {
      const entry = defaults.get(whole);
      if (entry && named.test(entry.value)) found.set(entry.line, entry);
      continue;
    }
    const variable = /^\$\{?([A-Za-z_]\w*)\}?/.exec(named.exec(reference)?.[1] ?? "")?.[1];
    const entry = variable === undefined ? undefined : defaults.get(variable);
    if (entry) found.set(entry.line, entry);
  }
  return [...found.values()];
}
