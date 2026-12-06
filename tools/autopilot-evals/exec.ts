import { execFile } from "node:child_process";

import { guardCommand } from "./targets.js";

export interface ExecOptions {
  cwd?: string;
}
export type Exec = (file: string, args: readonly string[], options?: ExecOptions) => Promise<string>;

export const runCommand: Exec = (file, args, options = {}) =>
  new Promise((resolve, reject) => {
    execFile(file, [...args], { cwd: options.cwd, maxBuffer: 64 * 1024 * 1024 }, (error, stdout, stderr) => {
      if (error) reject(new Error(`${file} ${args.join(" ")} failed: ${stderr.trim() || error.message}`));
      else resolve(stdout);
    });
  });

/** Every command passes the evaluation-copy guard before it runs. */
export function guarded(exec: Exec, allowed: ReadonlySet<string>): Exec {
  return async (file, args, options) => {
    guardCommand(file, args, allowed);
    return exec(file, args, options);
  };
}
