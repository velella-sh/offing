import { randomUUID } from "node:crypto";
import { link, lstat, mkdir, readFile, rename, rm, unlink, writeFile } from "node:fs/promises";
import { dirname, join, relative, resolve } from "node:path";
import { isSafeTreePath } from "../fleet/git.js";

const maxFileBytes = 1024 * 1024;

export interface WorkflowEdit {
  readonly path: string;
  readonly before: string | null;
  readonly after: string | null;
}

function isMissing(error: unknown): boolean {
  return typeof error === "object" && error !== null && "code" in error && error.code === "ENOENT";
}

export async function inspectPath(root: string, path: string, directories: boolean) {
  if (!isSafeTreePath(path)) throw new Error("Unsafe repository path.");
  const parts = path.split("/");
  let target = root;
  for (const [index, part] of parts.entries()) {
    target = join(target, part);
    const info = await lstat(target).catch((error: unknown) => {
      if (isMissing(error)) return undefined;
      throw error;
    });
    if (!info) return undefined;
    const directory = directories || index < parts.length - 1;
    if (directory ? !info.isDirectory() : !info.isFile()) {
      throw new Error("Expected a regular repository entry without symbolic links.");
    }
    if (!directory) return info;
  }
  return lstat(target);
}

export async function readAdoptionFile(root: string, path: string): Promise<string | null> {
  const info = await inspectPath(root, path, false);
  if (!info) return null;
  if (info.size > maxFileBytes) throw new Error("Repository input exceeds the adoption file size limit.");
  return readFile(join(root, path), "utf8");
}

async function ensureParent(root: string, path: string): Promise<void> {
  const parts = path.split("/").slice(0, -1);
  let parent = root;
  for (const part of parts) {
    parent = join(parent, part);
    await mkdir(parent).catch((error: unknown) => {
      if (typeof error !== "object" || error === null || !("code" in error) || error.code !== "EEXIST") throw error;
    });
    await inspectPath(root, relative(root, parent).replaceAll("\\", "/"), true);
  }
}

/** Replace one regular file whose content still matches the reviewed edit. */
export async function writeWorkflowEdit(root: string, edit: WorkflowEdit): Promise<void> {
  const { path, before, after } = edit;
  if ((await readAdoptionFile(root, path)) !== before) throw new Error(`Managed file changed: ${path}`);
  const target = resolve(root, path);
  if (after === null) {
    if (before !== null) await unlink(target);
    return;
  }
  if (Buffer.byteLength(after) > maxFileBytes) throw new Error("Managed file exceeds the adoption file size limit.");
  await ensureParent(root, path);
  const temporary = join(dirname(target), `.offing-${randomUUID()}.tmp`);
  try {
    const current = await inspectPath(root, path, false);
    await writeFile(temporary, after, { flag: "wx", mode: current?.mode ?? 0o644 });
    if ((await readAdoptionFile(root, path)) !== before) throw new Error(`Managed file changed: ${path}`);
    if (before === null) await link(temporary, target);
    else await rename(temporary, target);
  } finally {
    await rm(temporary, { force: true });
  }
}
