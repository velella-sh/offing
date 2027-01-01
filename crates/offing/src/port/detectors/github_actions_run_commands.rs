//! Port of `src/detectors/github-actions-run-commands.ts`.

use std::sync::LazyLock;

use fancy_regex::Regex as FancyRegex;
use serde::{Deserialize, Serialize};

use crate::port::required::js_trim;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShellCommand {
    pub words: Vec<String>,
    pub line: usize,
}

static HEREDOC: LazyLock<FancyRegex> = LazyLock::new(|| {
    FancyRegex::new(r#"(?<!<)<<(?!<)-?[ \t]*\\?["']?([A-Za-z_]\w*)"#).expect("heredoc regex")
});

static PART: LazyLock<FancyRegex> = LazyLock::new(|| {
    FancyRegex::new(
        r#"(\$\{\{.*?\}\})|'([^']*)'?|"((?:\\[\s\S]|[^"\\])*)"?|([\\`]\r?\n)|\\([\s\S])|((?<![^\s;&|()])#[^\n]*)|([;&|()\n])|([ \t\r]+)|([^\s'"\\;&|()#$]+|[\s\S])"#,
    )
    .expect("shell part regex")
});

fn prefixes(word: &str) -> bool {
    matches!(
        word,
        "sudo" | "then" | "do" | "else" | "elif" | "if" | "while" | "time" | "exec" | "!" | "{"
    )
}

fn assignment(word: &str) -> bool {
    let Some(eq) = word.find('=') else {
        return false;
    };
    eq > 0
        && word[..eq]
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_')
}

/// A heredoc body is data, not commands. Its lines are blanked so the line numbers stay.
pub fn without_heredocs(script: &str) -> String {
    let mut end: Option<String> = None;
    let mut lines = Vec::new();
    for line in script.split('\n') {
        if end.is_none() {
            end = HEREDOC
                .captures(line)
                .ok()
                .flatten()
                .and_then(|captures| captures.get(1).map(|m| m.as_str().to_owned()));
            lines.push(line.to_owned());
        } else {
            if js_trim(line) == end.as_deref().unwrap_or("") {
                end = None;
            }
            lines.push(String::new());
        }
    }
    lines.join("\n")
}

/// Drops what may stand before a command: keywords, assignments, `sudo` and its options.
pub fn without_prefix(words: &[String]) -> Vec<String> {
    let start = words.iter().enumerate().position(|(index, word)| {
        !(prefixes(word) || assignment(word) || (index > 0 && word.starts_with('-')))
    });
    match start {
        Some(start) => words[start..].to_vec(),
        None => Vec::new(),
    }
}

/// A shell script read as a list of commands. Only words are split; nothing is evaluated.
pub fn shell_commands(script: &str) -> Vec<ShellCommand> {
    let cleaned = without_heredocs(script);
    let mut commands = Vec::new();
    let mut words: Vec<String> = Vec::new();
    let mut word: Option<String> = None;
    let mut line = 0usize;
    let mut first = 0usize;
    let end_word =
        |word: &mut Option<String>, words: &mut Vec<String>, line: usize, first: &mut usize| {
            if let Some(value) = word.take() {
                if words.is_empty() {
                    *first = line;
                }
                words.push(value);
            }
        };
    let end_command = |words: &mut Vec<String>, commands: &mut Vec<ShellCommand>, first: usize| {
        let command = without_prefix(words);
        if !command.is_empty() {
            commands.push(ShellCommand {
                words: command,
                line: first,
            });
        }
        words.clear();
    };
    for result in PART.find_iter(&cleaned) {
        let Ok(matched) = result else { continue };
        let text = matched.as_str();
        let caps = PART.captures(text).ok().flatten();
        let piece = caps.as_ref().and_then(|c| {
            c.get(1)
                .or_else(|| c.get(2))
                .or_else(|| c.get(3))
                .or_else(|| c.get(5))
                .or_else(|| c.get(9))
        });
        if let Some(piece) = piece {
            word = Some(format!("{}{}", word.unwrap_or_default(), piece.as_str()));
        } else if caps.as_ref().and_then(|c| c.get(7)).is_some() {
            end_word(&mut word, &mut words, line, &mut first);
            end_command(&mut words, &mut commands, first);
        } else if caps.as_ref().and_then(|c| c.get(8)).is_some()
            || caps.as_ref().and_then(|c| c.get(6)).is_some()
        {
            end_word(&mut word, &mut words, line, &mut first);
        }
        line += text.matches('\n').count();
    }
    end_word(&mut word, &mut words, line, &mut first);
    end_command(&mut words, &mut commands, first);
    commands
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_words_without_expanding() {
        let commands = shell_commands("A=1 sudo -E env 'x y' \"z\" a\\ b; ls");
        assert_eq!(
            commands
                .iter()
                .map(|command| command.words.clone())
                .collect::<Vec<_>>(),
            vec![
                vec![
                    "env".to_owned(),
                    "x y".to_owned(),
                    "z".to_owned(),
                    "a b".to_owned()
                ],
                vec!["ls".to_owned()]
            ]
        );
    }
}
