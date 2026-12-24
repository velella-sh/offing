import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { chmod, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import test from "node:test";

const script = resolve("integrations/devcontainer/offing/install.sh");

test("Dev Container feature installs the pinned version and scans only on request", {
  skip: process.platform === "win32",
}, async () => {
  const root = await mkdtemp(join(tmpdir(), "offing-feature-"));
  try {
    await writeFile(join(root, "npm"), '#!/bin/sh\necho "$@" > "$OFFING_SHARE.npm"\n');
    await chmod(join(root, "npm"), 0o755);
    for (const [scan, command] of [
      ["false", ":"],
      ["true", "offing scan"],
    ] as const) {
      const share = join(root, scan);
      const env = { PATH: `${root}:/usr/bin:/bin`, VERSION: "1.2.3", SCANONCREATE: scan, OFFING_SHARE: share };
      execFileSync("/bin/sh", [script], { cwd: root, env });
      assert.equal(await readFile(join(share, "post-create.sh"), "utf8"), `#!/bin/sh\n${command}\n`);
      assert.match(await readFile(`${share}.npm`, "utf8"), /^install --global .* @velella\/offing@1\.2\.3$/m);
    }
  } finally {
    await rm(root, { recursive: true, force: true });
  }
});
