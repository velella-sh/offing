export const MAX_ANSWER_BYTES = 1_000_000;
export const MAX_ANSWER_BLOCKS = 100;

export type BlockReason = "unsupported-language" | "invalid-virtual-path" | "unclosed-fence" | "empty-block";
export type BlockKind = "typed" | "shell" | "inline" | "prose" | "unavailable";

export interface AnswerBlock {
  /** One-based ordinal in document order. */
  number: number;
  kind: BlockKind;
  /** Original one-based line at the opening fence or the inline example. */
  line: number;
  /** For fenced content, the next line after the opening fence. Otherwise the source line itself. */
  contentLine: number;
  sections: readonly string[];
  historical: boolean;
  language?: string;
  virtualPath?: string;
  reason?: BlockReason;
  /** Ephemeral scanner input. Shared reports omit this field. */
  content: string;
}

export interface AnswerExtraction {
  blocks: AnswerBlock[];
  truncated?: "byte-limit" | "block-limit";
}

/** Maps a one-based local line to the original document. */
export function answerSourceLine(block: AnswerBlock, localLine: number): number {
  return block.contentLine + localLine - 1;
}
