import { MAX_ANSWER_BLOCKS, MAX_ANSWER_BYTES, type AnswerBlock, type AnswerExtraction } from "./contracts.js";
import { virtualPath } from "./virtual-path.js";

const shells = new Set(["sh", "shell", "bash", "zsh", "console", "shell-session"]);
const opening = /^ {0,3}(`{3,}|~{3,})\s*(.*?)\s*$/;
const heading = /^ {0,3}(#{1,6})\s+(.*?)(?:\s+#+)?\s*$/;
const negative =
  /(?:\b(?:historical|legacy example|previously|used to|negative example|do not use|avoid this|before migration|obsolete example)\b|\bbad example\b)/i;
const looksActionable = /^\s*(?:\$\s+)?(?:npm|pnpm|yarn|bun|pip3?|uv|nvm|pyenv)\s+/;
const inlineCode = /(`+)([^`]+)\1/g;

interface Fence {
  marker: string;
  label: string;
  line: number;
  sections: string[];
  historical: boolean;
  content: string[];
}

function startsFence(literal: string, line: number, sections: string[], historical: boolean): Fence | undefined {
  const match = opening.exec(literal);
  if (!match?.[1]) return undefined;
  const label = match[2] ?? "";
  if (match[1].startsWith("`") && label.includes("`")) return undefined;
  return { marker: match[1], label, line, sections, historical, content: [] };
}

type BlockData = Omit<AnswerBlock, "number">;

function fencedBlock(fence: Fence, closed: boolean): BlockData {
  const content = fence.content.join("\n");
  const [language = "", label, extra] = fence.label.trim().split(/\s+/);
  const base = {
    line: fence.line,
    contentLine: fence.line + 1,
    sections: fence.sections,
    historical: fence.historical,
    language: language.toLowerCase(),
    content,
  };
  if (!closed) return { ...base, kind: "unavailable", reason: "unclosed-fence" };
  if (!content.trim()) return { ...base, kind: "unavailable", reason: "empty-block" };
  if (shells.has(base.language)) return { ...base, kind: "shell" };
  if (extra) return { ...base, kind: "unavailable", reason: "invalid-virtual-path" };
  const path = virtualPath(base.language, label, content);
  return "reason" in path
    ? { ...base, kind: "unavailable", reason: path.reason }
    : { ...base, kind: "typed", virtualPath: path.path };
}

function closesFence(line: string, marker: string): boolean {
  const closing = /^ {0,3}(`{3,}|~{3,})\s*$/.exec(line)?.[1];
  return closing !== undefined && closing[0] === marker[0] && closing.length >= marker.length;
}

function inlineBlocks(content: string, line: number, sections: string[], historical: boolean): BlockData[] {
  const base = { line, contentLine: line, sections, historical };
  const snippets = [...content.matchAll(inlineCode)].flatMap((match) =>
    looksActionable.test(match[2] ?? "") ? [match[2] ?? ""] : [],
  );
  if (snippets.length) return snippets.map((snippet) => ({ ...base, kind: "inline", content: snippet }));
  if (looksActionable.test(content)) return [{ ...base, kind: "shell", content }];
  if (/\b(?:install|upgrade|require)\b.*\b(?:npm|pip|node(?:\.js)?|python)\b/i.test(content)) {
    return [{ ...base, kind: "prose", content: "" }];
  }
  return [];
}

class DocumentReader {
  private fence: Fence | undefined;
  private sections = new Map<number, string>();
  private previous = "";
  private comment = false;

  read(line: string, number: number): BlockData[] {
    if (this.fence) {
      if (!closesFence(line, this.fence.marker)) {
        this.fence.content.push(line);
        return [];
      }
      const result = fencedBlock(this.fence, true);
      this.fence = undefined;
      this.previous = "";
      return [result];
    }
    if (this.hidden(line)) return [];
    const match = heading.exec(line);
    if (match?.[1] && match[2]) {
      for (const level of this.sections.keys()) if (level >= match[1].length) this.sections.delete(level);
      this.sections.set(match[1].length, match[2].slice(0, 160));
      this.previous = "";
      return [];
    }
    const sections = [...this.sections.values()];
    const contextIsHistorical = sections.some((section) => negative.test(section)) || negative.test(this.previous);
    this.fence = startsFence(line, number, sections, contextIsHistorical);
    if (this.fence) return [];
    // Blank lines preserve the qualifier immediately before an example.
    if (line.trim()) this.previous = line.slice(0, 300);
    return inlineBlocks(line, number, sections, contextIsHistorical || negative.test(line));
  }

  private hidden(line: string): boolean {
    if (this.comment) {
      if (line.includes("-->")) this.comment = false;
      return true;
    }
    if (line.trimStart().startsWith("<!--")) {
      this.comment = !line.includes("-->");
      return true;
    }
    return /^\s*>/.test(line);
  }

  finish(): BlockData[] {
    return this.fence ? [fencedBlock(this.fence, false)] : [];
  }
}

export function extractAnswer(content: string): AnswerExtraction {
  if (Buffer.byteLength(content) > MAX_ANSWER_BYTES) return { blocks: [], truncated: "byte-limit" };
  const reader = new DocumentReader();
  const blocks: AnswerBlock[] = [];
  let line = 0;
  for (const literal of content.split(/\r\n|\n|\r/)) {
    for (const block of reader.read(literal, ++line)) {
      if (blocks.length === MAX_ANSWER_BLOCKS) return { blocks, truncated: "block-limit" };
      blocks.push({ number: blocks.length + 1, ...block });
    }
  }
  for (const block of reader.finish()) {
    if (blocks.length === MAX_ANSWER_BLOCKS) return { blocks, truncated: "block-limit" };
    blocks.push({ number: blocks.length + 1, ...block });
  }
  return { blocks };
}
