/** A shell script read as a list of commands. Only words are split; nothing is expanded or evaluated. */
export interface ShellCommand {
  words: string[];
  /** 0-based line of the command within the script. */
  line: number;
}

const HEREDOC = /(?<!<)<<(?!<)-?[ \t]*\\?["']?([A-Za-z_]\w*)/;

const PART =
  /(\$\{\{.*?\}\})|'([^']*)'?|"((?:\\[\s\S]|[^"\\])*)"?|([\\`]\r?\n)|\\([\s\S])|((?<![^\s;&|()])#[^\n]*)|([;&|()\n])|([ \t\r]+)|([^\s'"\\;&|()#$]+|[\s\S])/g;

const PREFIXES = new Set(["sudo", "then", "do", "else", "elif", "if", "while", "time", "exec", "!", "{"]);

/** A heredoc body is data, not commands. Its lines are blanked so the line numbers stay. */
function withoutHeredocs(script: string): string {
  let end: string | undefined;
  return script
    .split("\n")
    .map((line) => {
      if (end === undefined) {
        end = HEREDOC.exec(line)?.[1];
        return line;
      }
      if (line.trim() === end) end = undefined;
      return "";
    })
    .join("\n");
}

/** Drops what may stand before a command: keywords, assignments, `sudo` and its options. */
function withoutPrefix(words: string[]): string[] {
  const start = words.findIndex(
    (word, index) => !(PREFIXES.has(word) || /^\w+=/.test(word) || (index > 0 && word.startsWith("-"))),
  );
  return start === -1 ? [] : words.slice(start);
}

export function shellCommands(script: string): ShellCommand[] {
  const commands: ShellCommand[] = [];
  let words: string[] = [];
  let word: string | undefined;
  let line = 0;
  let first = 0;
  const endWord = () => {
    if (word === undefined) return;
    if (words.length === 0) first = line;
    words.push(word);
    word = undefined;
  };
  const endCommand = () => {
    endWord();
    const command = withoutPrefix(words);
    if (command.length > 0) commands.push({ words: command, line: first });
    words = [];
  };
  for (const match of withoutHeredocs(script).matchAll(PART)) {
    const [text, expression, single, double, , escaped, comment, separator, space, plain] = match;
    const piece = expression ?? single ?? double ?? escaped ?? plain;
    if (piece !== undefined) word = (word ?? "") + piece;
    else if (separator !== undefined) endCommand();
    else if (space !== undefined || comment !== undefined) endWord();
    line += text.split("\n").length - 1;
  }
  endCommand();
  return commands;
}
