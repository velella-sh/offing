import { MAXIMUM_INPUT_BYTES, classifyReferences } from "./reference.js";
import type { CiParseResult, CiReference } from "./reference.js";

/** Comments, strings, names, then any other character, so two tokens are never joined across punctuation. */
const TOKEN =
  /\/\/[^\n]*|\/\*[\s\S]*?(?:\*\/|$)|'''[\s\S]*?(?:'''|$)|"""[\s\S]*?(?:"""|$)|'(?:\\.|[^'\\\n])*'|"(?:\\.|[^"\\\n])*"|[A-Za-z_]\w*|\S/g;

interface Token {
  text: string;
  line: number;
}

function tokenize(contents: string): Token[] {
  const tokens: Token[] = [];
  let line = 1;
  let offset = 0;
  for (const match of contents.matchAll(TOKEN)) {
    for (; offset < match.index; offset += 1) if (contents[offset] === "\n") line += 1;
    if (!match[0].startsWith("//") && !match[0].startsWith("/*")) tokens.push({ text: match[0], line });
  }
  return tokens;
}

/** The literal at `index`, or nothing for a variable or expression. A concatenation is dynamic. */
function literal(tokens: readonly Token[], index: number): CiReference | undefined {
  const token = tokens[index];
  const quote = token && /^('''|"""|'|")([\s\S]*)\1$/.exec(token.text);
  if (!token || !quote) return undefined;
  const value = quote[2] ?? "";
  return { value: tokens[index + 1]?.text === "+" ? `${value}$` : value, line: token.line };
}

/** `image 'x'` inside one `docker { … }` block. */
function blockImages(tokens: readonly Token[], open: number): CiReference[] {
  const images: CiReference[] = [];
  let depth = 0;
  for (let index = open; index < tokens.length; index += 1) {
    const text = tokens[index]?.text;
    if (text === "{") depth += 1;
    else if (text === "}" && --depth === 0) break;
    else if (text === "image") {
      const found = literal(tokens, tokens[index + 1]?.text === "(" ? index + 2 : index + 1);
      if (found) images.push(found);
    }
  }
  return images;
}

/** `docker { image 'x' }`, `agent { docker 'x' }` and `docker.image('x')`. */
function dockerImages(tokens: readonly Token[], index: number): CiReference[] {
  const next = tokens[index + 1]?.text;
  if (next === "{") return blockImages(tokens, index + 1);
  const call = next === "." && tokens[index + 2]?.text === "image" && tokens[index + 3]?.text === "(";
  if (!call && tokens[index - 1]?.text !== "{") return [];
  const found = literal(tokens, call ? index + 4 : index + 1);
  return found ? [found] : [];
}

/** Reads a Jenkinsfile as text. Groovy is never evaluated, so only literal Docker agent images are found. */
export function parseJenkinsfile(contents: string): CiParseResult {
  if (Buffer.byteLength(contents, "utf8") > MAXIMUM_INPUT_BYTES) return { declarations: [], unclassified: [] };
  const tokens = tokenize(contents);
  return classifyReferences(
    tokens.flatMap((token, index) => (token.text === "docker" ? dockerImages(tokens, index) : [])),
  );
}
