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
