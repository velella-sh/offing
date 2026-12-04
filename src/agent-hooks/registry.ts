import { readdir } from "node:fs/promises";

import type { HostHook } from "./types.js";

const hostsDirectory = new URL("./hosts/", import.meta.url);

function isHostModule(value: unknown): value is { hostHook: HostHook } {
  return (
    typeof value === "object" &&
    value !== null &&
    "hostHook" in value &&
    typeof value.hostHook === "object" &&
    value.hostHook !== null
  );
}

let builtIn: Promise<HostHook[]> | undefined;

/**
 * Every host module in a directory, ordered by file name. A module is any `<id>.js` that exports `hostHook`; the
 * file name is the host id, so two hosts can never collide and no list needs an entry.
 */
export async function loadHostHooks(directory: URL = hostsDirectory): Promise<HostHook[]> {
  const files = (await readdir(directory)).filter((name) => name.endsWith(".js")).sort();
  return Promise.all(files.map((file) => loadHostHook(file, directory)));
}

async function loadHostHook(file: string, directory: URL): Promise<HostHook> {
  const module: unknown = await import(new URL(file, directory).href);
  if (!isHostModule(module)) throw new Error(`${file} does not export hostHook.`);
  const { hostHook } = module;
  if (hostHook.stability !== "stable" && hostHook.stability !== "beta")
    throw new Error(`${file} must declare stable or beta hook support.`);
  return hostHook;
}

/** A per-edit process needs only the requested host. Validate the ID before resolving the file. */
export async function builtInHostHook(id: string): Promise<HostHook | undefined> {
  if (!/^[a-z][a-z0-9-]*$/.test(id)) return undefined;
  const hook = await loadHostHook(`${id}.js`, hostsDirectory);
  return hook.adapter.id === id ? hook : undefined;
}

/** The built-in hosts, loaded once. */
export function builtInHostHooks(): Promise<HostHook[]> {
  builtIn ??= loadHostHooks();
  return builtIn;
}
