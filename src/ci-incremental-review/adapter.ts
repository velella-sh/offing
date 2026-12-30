import { git } from "../diff.js";
import { graphFile, planAffected, type AffectedPlan } from "./affected.js";

const metadata = /\.ya?ml$/i;

function fields(output: Buffer): string[] {
  return output.toString().split("\0").filter(Boolean);
}

interface Entry {
  path: string;
  mode: string;
  object: string;
}

function entries(repository: string, ref: string): Entry[] {
  return fields(git(repository, ["ls-tree", "-r", "-z", "--full-tree", ref])).map((entry) => {
    const [info = "", path = ""] = entry.split("\t");
    const [mode = "", , object = ""] = info.split(" ");
    return { path, mode, object };
  });
}

/** Many blobs from one `git` process, in the order asked: each is `<id> blob <size>`, the bytes and a newline. */
function blobs(repository: string, objects: readonly string[]): string[] {
  if (!objects.length) return [];
  const output = git(repository, ["cat-file", "--batch"], Buffer.from(objects.join("\n") + "\n"));
  let at = 0;
  return objects.map(() => {
    const start = output.indexOf("\n", at) + 1;
    const size = Number(output.subarray(at, start).toString().trim().split(" ")[2]);
    at = start + size + 1;
    return output.subarray(start, start + size).toString();
  });
}

/** Every path of one commit, with the text of the YAML files that carry references when `read` asks for it. */
function tree(repository: string, listed: readonly Entry[], read: boolean): Map<string, string | undefined> {
  const wanted = read
    ? listed.filter(({ path, mode }) => graphFile(path) && metadata.test(path) && mode !== "120000")
    : [];
  const contents = blobs(
    repository,
    wanted.map(({ object }) => object),
  );
  const found = new Map<string, string | undefined>(listed.map(({ path }) => [path, undefined]));
  wanted.forEach(({ path }, index) => found.set(path, contents[index]));
  return found;
}

export interface IncrementalPlan {
  plan: AffectedPlan;
  /** The paths of the closure that each commit holds. */
  base: string[];
  head: string[];
}

export function planIncrementalRange(repository: string, base: string, head: string): IncrementalPlan {
  const changed = fields(git(repository, ["diff", "--name-only", "--no-renames", "-z", base, head, "--"]));
  const listed = [entries(repository, base), entries(repository, head)] as const;
  // A change outside the graph is a full evaluation whatever the files say, so they are not read.
  const read = changed.every(graphFile);
  const before = tree(repository, listed[0], read);
  const after = tree(repository, listed[1], read);
  const links = new Set(listed.flat().flatMap(({ path, mode }) => (mode === "120000" ? [path] : [])));
  let plan = planAffected({ changed, base: before, head: after });
  if (plan.mode === "incremental" && plan.files.some((path) => links.has(path))) {
    plan = { mode: "full", reasons: ["symbolic-link"] };
  }
  const files = plan.mode === "incremental" ? plan.files : [];
  return { plan, base: files.filter((path) => before.has(path)), head: files.filter((path) => after.has(path)) };
}
