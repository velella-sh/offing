const fs = require("node:fs");
const path = require("node:path");

const stateDir = process.env.STATE_DIR;
fs.writeFileSync(path.join(stateDir, "child-ready.txt"), "ready");

function waitForParentExit() {
  if (fs.existsSync(path.join(stateDir, "parent-exit.txt"))) {
    fs.writeFileSync(path.join(stateDir, "child-after-parent.txt"), "open");
    process.stdout.write("child-stdout-after-parent\n");
    process.stderr.write("child-stderr-after-parent\n");
    setTimeout(() => {
      fs.writeFileSync(path.join(stateDir, "child-end.txt"), "closed");
      process.exit(0);
    }, 2500);
    return;
  }
  setTimeout(waitForParentExit, 10);
}

waitForParentExit();
