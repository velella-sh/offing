// Preload for the TypeScript CLI. It lets a recorded `mcp` or `lsp` session act as a client that waits for each answer
// before it sends the next message. A case hands over all input at once, and the TypeScript servers stop when their
// input ends, before they have answered. A server that finishes its answers first needs no such help.
import { readFileSync } from "node:fs";
import { PassThrough } from "node:stream";

const command = process.argv[2];
if (command === "mcp" || command === "lsp") {
  const input = readFileSync(0);
  const messages = [];
  if (command === "mcp") {
    for (const line of input.toString().split("\n")) if (line) messages.push([`${line}\n`, JSON.parse(line)]);
  } else {
    for (let at = 0; at < input.length; ) {
      const body = input.indexOf("\r\n\r\n", at) + 4;
      const end = body + Number(/Content-Length: (\d+)/.exec(input.subarray(at, body).toString())[1]);
      messages.push([input.subarray(at, end), JSON.parse(input.subarray(body, end).toString())]);
      at = end;
    }
  }

  let output = "";
  let check = () => {};
  const write = process.stdout.write.bind(process.stdout);
  process.stdout.write = (chunk, ...rest) => {
    output += chunk.toString();
    check();
    return write(chunk, ...rest);
  };
  const until = (done) =>
    new Promise((answered) => {
      check = () => done() && answered();
      check();
    });

  const stdin = new PassThrough();
  Object.defineProperty(process, "stdin", { value: stdin });
  let opened = 0;
  const converse = async () => {
    for (const [text, { id, method }] of messages) {
      stdin.write(text);
      if (id !== undefined) await until(() => new RegExp(`"id":${id}[,}]`).test(output));
      if (method === "textDocument/didOpen") {
        opened += 1;
        await until(() => output.split('"textDocument/publishDiagnostics"').length > opened);
      }
    }
    stdin.end();
  };
  void converse();
}
