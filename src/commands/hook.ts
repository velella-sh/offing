import { runHook } from "../agent-hooks/command.js";
import type { CliCommand } from "./types.js";

/** `hook`: answers one agent host's post-edit hook in that host's own protocol. */
export const command: CliCommand = {
  name: "hook",
  flags: ["--fail-on"],
  example: "offing hook claude-code",
  usage: [
    "  offing hook <host> [--fail-on <severity|none>]   # check the file an agent just wrote and answer in its hook protocol",
    "  offing hook session-start <host>   # supply cached lifecycle evidence at session start",
    "  offing hook session-end <host>   # close the session in local agent memory",
  ],
  async run(args) {
    return runHook(args);
  },
};
