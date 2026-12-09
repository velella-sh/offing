import assert from "node:assert/strict";
import { mkdtemp, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { PassThrough } from "node:stream";
import { after, test } from "node:test";

import type { Finding, ScanResult } from "../src/domain.js";
import { browseFindings, canBrowse, editorCommand, reduce, renderList } from "../src/tui.js";
import { runCli } from "./cli-runner.js";

const roots: string[] = [];
after(async () => {
  await Promise.all(roots.map((root) => rm(root, { recursive: true, force: true })));
});

const finding = (path: string, line?: number): Finding =>
  ({
    id: "f",
    title: "Old thing",
    severity: "high",
    location: { path, ...(line ? { line } : {}) },
  }) as unknown as Finding;

test("keys move the selection within bounds and switch views", () => {
  let state = reduce({ view: "list", selected: 0 }, { name: "up" }, 2);
  assert.equal(state.selected, 0);
  state = reduce(state, { name: "j" }, 2);
  state = reduce(state, { name: "down" }, 2);
  assert.equal(state.selected, 1);
  state = reduce(state, { name: "return" }, 2);
  assert.equal(state.view, "detail");
  assert.equal(reduce(state, { name: "o" }, 2).open, true);
  assert.equal(reduce(state, { name: "escape" }, 2).view, "list");
  assert.equal(reduce(state, { name: "c", ctrl: true }, 2).quit, true);
  assert.equal(reduce({ view: "list", selected: 0 }, { name: "return" }, 0).view, "list");
});

test("detail keys and raw sequences reach the same actions as named keys", () => {
  const detail = { view: "detail" as const, selected: 1 };
  assert.equal(reduce(detail, { name: "b" }, 3).view, "list");
  assert.equal(reduce(detail, { name: "left" }, 3).view, "list");
  assert.equal(reduce(detail, { name: "z" }, 3).view, "detail");
  assert.equal(reduce({ view: "list", selected: 0 }, { sequence: "q" }, 3).quit, true);
  assert.equal(reduce({ view: "list", selected: 0 }, { name: "o" }, 3).open, true);
  assert.equal(reduce({ view: "list", selected: 2 }, { name: "k" }, 3).selected, 1);
  assert.equal(reduce({ view: "list", selected: 1 }, { sequence: "unknown" }, 3).selected, 1);
  // The open request is one keypress, not sticky state.
  assert.equal(reduce({ view: "detail", selected: 0, open: true }, { name: "z" }, 2).open, undefined);
});

test("the list marks the selected finding and shows its location", () => {
  const result = { root: "/r", findings: [finding("package.json", 3), finding("a.js")] } as unknown as ScanResult;
  const text = renderList(result, 1);
  assert.match(text, /^ {2}HIGH {5}Old thing {2}package\.json:3$/m);
  assert.match(text, /^> HIGH {5}Old thing {2}a\.js$/m);
});

test("editorCommand jumps to the line for known editors and stays inside the repository", () => {
  const root = resolve("repo");
  const file = resolve(root, "package.json");
  assert.deepEqual(editorCommand(root, finding("package.json", 4), { EDITOR: "vim" }), {
    command: "vim",
    args: ["+4", file],
  });
  assert.deepEqual(editorCommand(root, finding("package.json", 4), { VISUAL: "code -r" }), {
    command: "code",
    args: ["-r", "--goto", `${file}:4`],
  });
  assert.deepEqual(editorCommand(root, finding("package.json"), { EDITOR: "nano" }), { command: "nano", args: [file] });
  assert.equal(editorCommand(root, finding("../secret", 1), { EDITOR: "vim" }), undefined);
  assert.equal(editorCommand(root, finding(resolve("elsewhere/x"), 1), { EDITOR: "vim" }), undefined);
});

test("the browser needs a TTY on both ends", () => {
  assert.equal(canBrowse({ isTTY: true }, { isTTY: true }), true);
  assert.equal(canBrowse({ isTTY: true }, {}), false);
  assert.equal(canBrowse({}, { isTTY: true }), false);
});

test("scan --interactive falls back to the text report when not a terminal", async () => {
  const root = await mkdtemp(join(tmpdir(), "offing-tui-"));
  roots.push(root);
  await writeFile(join(root, "package.json"), JSON.stringify({ name: "x", dependencies: { request: "2.88.2" } }));
  const plain = await runCli(["scan", root]);
  const interactive = await runCli(["scan", root, "--interactive"]);
  assert.equal(plain.code, 0);
  assert.equal(interactive.code, 0);
  assert.equal(interactive.stdout, plain.stdout);
});

const fullFinding = (path: string, line?: number, title = "Old thing"): Finding =>
  ({
    id: `f-${path}`,
    ruleId: "rule.example",
    title,
    severity: "high",
    summary: `${title} summary`,
    location: { path, ...(line ? { line } : {}) },
    sources: [{ title: "Notice", url: "https://example.test/notice" }],
  }) as unknown as Finding;

function fakeTerminal() {
  const input = new PassThrough() as unknown as NodeJS.ReadStream & PassThrough;
  const modes: boolean[] = [];
  Object.assign(input, {
    isTTY: true,
    setRawMode(mode: boolean) {
      modes.push(mode);
      return input;
    },
  });
  let written = "";
  const output = {
    write(text: string) {
      written += text;
      return true;
    },
  } as unknown as NodeJS.WriteStream;
  return { input, output, modes, text: () => written };
}

test("browseFindings with no findings prints the empty list and never touches the terminal", async () => {
  const terminal = fakeTerminal();
  await browseFindings({ root: "/r", findings: [] } as unknown as ScanResult, terminal);
  assert.equal(terminal.text(), "Offing: no findings.\n");
  assert.deepEqual(terminal.modes, []);
});

test("browseFindings moves, shows details, runs the editor without a shell, and restores the terminal", async () => {
  const root = await mkdtemp(join(tmpdir(), "offing-tui-browse-"));
  roots.push(root);
  const result = {
    root,
    findings: [fullFinding("package.json", 2), fullFinding("src/app.js", 7, "Second thing"), fullFinding("../x", 1)],
  } as unknown as ScanResult;
  const terminal = fakeTerminal();
  const done = browseFindings(result, { ...terminal, env: { VISUAL: "true" } });
  // j selects the second finding, enter shows its detail, o runs the editor, b goes back,
  // j selects the finding outside the repository whose open request is ignored, and q quits.
  for (const key of ["j", "\r", "o", "b", "j", "o", "q"]) terminal.input.write(key);
  await done;
  const text = terminal.text();
  assert.match(text, /^> HIGH {5}Second thing {2}src\/app\.js:7$/m);
  assert.match(text, /HIGH Second thing\nID: f-src\/app\.js\nRule: rule\.example/);
  assert.match(text, /o open in editor · b or esc back · q quit/);
  assert.match(text, /^> HIGH {5}Old thing {2}\.\.\/x:1$/m);
  assert.ok(text.endsWith("\u001b[2J\u001b[H"), "the screen is cleared on exit");
  // Raw mode is entered, dropped once around the single editor run inside the repository, then released.
  assert.deepEqual(terminal.modes, [true, false, true, false]);
  assert.equal(terminal.input.isPaused(), true);
});

test("editorCommand passes file:line as one argument to the editors that expect it", () => {
  const root = resolve("repo");
  const file = resolve(root, "a.py");
  for (const editor of ["subl", "/usr/local/bin/zed", "mate"]) {
    assert.deepEqual(editorCommand(root, finding("a.py", 9), { EDITOR: editor }), {
      command: editor,
      args: [`${file}:9`],
    });
  }
  assert.deepEqual(editorCommand(root, finding("a.py", 9), { VISUAL: "/opt/bin/cursor.cmd" }), {
    command: "/opt/bin/cursor.cmd",
    args: ["--goto", `${file}:9`],
  });
  assert.equal(editorCommand(root, finding("a.py", 9), { VISUAL: "   " }), undefined);
});
