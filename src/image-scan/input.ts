import { execFile } from "node:child_process";
import { constants } from "node:fs";
import { mkdtemp, open, realpath, rm, stat } from "node:fs/promises";
import { tmpdir } from "node:os";
import { isAbsolute, join, resolve } from "node:path";
import { promisify } from "node:util";

import { parseImageReference } from "../detectors/container/parse-image.js";
import { OffingError } from "../offing-error.js";
import { relativePosix } from "../paths.js";
import { readArchive } from "./archive.js";

const execute = promisify(execFile);
const REFERENCE = "image:";

export interface ImageInput {
  target: string;
  pull?: boolean;
}

function reference(input: ImageInput): string | undefined {
  if (!input.target.startsWith(REFERENCE)) {
    if (input.pull) throw new OffingError("invalid-argument", "Image pulling requires an image:<ref> target.");
    return undefined;
  }
  const ref = input.target.slice(REFERENCE.length);
  if (!/^[a-zA-Z0-9][a-zA-Z0-9._/:@-]*$/.test(ref) || !parseImageReference(ref)) {
    throw new OffingError("invalid-argument", "Expected image:<ref> with a literal Docker image reference.");
  }
  return ref;
}

async function readFile(path: string): ReturnType<typeof readArchive> {
  if (!(await stat(path)).isFile()) throw new Error("Expected a regular image archive.");
  const file = await open(path, constants.O_RDONLY | constants.O_NONBLOCK);
  try {
    return await readArchive(file);
  } finally {
    await file.close();
  }
}

async function readLocalImage(ref: string, pull: boolean): ReturnType<typeof readArchive> {
  const cwd = await mkdtemp(join(tmpdir(), "offing-image-"));
  const options = { cwd, timeout: 10 * 60_000, windowsHide: true };
  try {
    // Pulling is explicit input acquisition. Neither inspect nor save pulls or starts an image.
    if (pull) await execute("docker", ["image", "pull", "--quiet", "--", ref], options);
    const inspected = await execute("docker", ["image", "inspect", "--format", "{{.Id}}", "--", ref], options);
    const id = inspected.stdout.trim();
    if (!/^sha256:[a-f0-9]{64}$/.test(id)) throw new Error("Docker did not return one image ID.");
    const archive = join(cwd, "image.tar");
    await execute("docker", ["image", "save", "--output", archive, "--", id], options);
    return await readFile(archive);
  } finally {
    await rm(cwd, { recursive: true, force: true });
  }
}

async function archivePath(target: string, root: string, workspaceOnly: boolean): Promise<string> {
  const absolute = await realpath(resolve(root, target));
  if (workspaceOnly) {
    const relative = relativePosix(await realpath(root), absolute);
    if (relative === ".." || relative.startsWith("../") || isAbsolute(relative)) {
      throw new Error("The image archive must be inside the scan root.");
    }
  }
  return absolute;
}

export async function readImage(
  input: ImageInput,
  root: string,
  workspaceOnly: boolean,
): ReturnType<typeof readArchive> {
  const ref = reference(input);
  try {
    return ref === undefined
      ? await readFile(await archivePath(input.target, root, workspaceOnly))
      : await readLocalImage(ref, input.pull === true);
  } catch (error) {
    const message = error instanceof Error ? error.message.trim() : String(error);
    throw new OffingError("invalid-input", `Cannot read image ${JSON.stringify(input.target)}: ${message}`);
  }
}
