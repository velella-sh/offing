import { createReadStream } from "node:fs";
import process from "node:process";
import { OffingError } from "../offing-error.js";

const maxPatchBytes = 2 * 1024 * 1024;
const maxPatchFiles = 200;

export class PatchReviewError extends OffingError {
  constructor(
    readonly status: "unsupported" | "conflict",
    message: string,
  ) {
    super("invalid-input", message);
  }
}

export function validatePatch(bytes: Buffer): void {
  if (bytes.length === 0 || bytes.length > maxPatchBytes) {
    throw new PatchReviewError("unsupported", "Supply a non-empty unified diff up to 2 MiB.");
  }
  const text = bytes.toString("utf8");
  if (
    text.includes("\0") ||
    /^(?:GIT binary patch|Binary files |(?:new file|old|new|deleted file) mode 120000)/m.test(text)
  ) {
    throw new PatchReviewError("unsupported", "Binary and symlink changes cannot be reviewed.");
  }
  const count = text.match(/^diff --git /gm)?.length ?? text.match(/^--- /gm)?.length ?? 0;
  if (count < 1 || count > maxPatchFiles) {
    throw new PatchReviewError("unsupported", "Supply a unified diff with 1 to 200 file changes.");
  }
}

export async function readPatch(file: string | undefined): Promise<Buffer> {
  const stream = file === undefined ? process.stdin : createReadStream(file);
  const chunks: Buffer[] = [];
  let size = 0;
  try {
    for await (const chunk of stream) {
      if (!Buffer.isBuffer(chunk)) throw new PatchReviewError("unsupported", "Patch input must be a byte stream.");
      size += chunk.length;
      if (size > maxPatchBytes) throw new PatchReviewError("unsupported", "Patch exceeds the 2 MiB input limit.");
      chunks.push(chunk);
    }
  } catch (error) {
    if (error instanceof PatchReviewError) throw error;
    throw new PatchReviewError("conflict", error instanceof Error ? error.message : String(error));
  }
  const bytes = Buffer.concat(chunks);
  validatePatch(bytes);
  return bytes;
}
