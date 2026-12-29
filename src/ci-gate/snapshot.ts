import { mkdir, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { git } from "../diff.js";

export async function ciSnapshotRepository(root: string, directory: string): Promise<string> {
  const format = git(root, ["rev-parse", "--show-object-format"]).toString().trim();
  const objects = git(root, ["rev-parse", "--path-format=absolute", "--git-path", "objects"]).toString().trimEnd();
  const repository = join(directory, "objects.git");
  git(directory, ["init", "--bare", "--template=", "--object-format=" + format, repository]);
  const info = join(repository, "info");
  const objectInfo = join(repository, "objects", "info");
  await Promise.all([mkdir(info, { recursive: true }), mkdir(objectInfo, { recursive: true })]);
  await Promise.all([
    writeFile(join(objectInfo, "alternates"), objects + "\n"),
    // Use the committed bytes even when the project customizes its distribution archives.
    writeFile(join(info, "attributes"), "* -export-ignore -export-subst\n"),
  ]);
  return repository;
}
