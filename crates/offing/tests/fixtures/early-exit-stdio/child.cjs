const fs = require("node:fs");
const path = require("node:path");

const stateDir = process.env.STATE_DIR;
const fail = (name, error) => {
  try {
    fs.writeFileSync(path.join(stateDir, `${name}.txt`), String(error));
  } catch {}
};
process.stdout.on("error", (error) => fail("stdout-error", error));
process.stderr.on("error", (error) => fail("stderr-error", error));
fs.writeFileSync(path.join(stateDir, "child-ready.txt"), "ready");

function waitForParentExit() {
  if (fs.existsSync(path.join(stateDir, "parent-exit.txt"))) {
    fs.writeFileSync(path.join(stateDir, "child-after-parent.txt"), "open");
    try {
      process.stdout.write("child-stdout-after-parent\n");
      process.stderr.write("child-stderr-after-parent\n");
    } catch (error) {
      fail("write-error", error);
    }
    setTimeout(() => {
      fs.writeFileSync(path.join(stateDir, "child-end.txt"), "closed");
      process.exit(0);
    }, 2500);
    return;
  }
  setTimeout(waitForParentExit, 10);
}

waitForParentExit();
