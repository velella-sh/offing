//! Port of `src/detectors/ci-images/parse-jenkinsfile.ts`.

use regex::Regex;
use std::sync::LazyLock;

use crate::port::detectors::ci_images::reference::{
    CiParseResult, CiReference, MAXIMUM_INPUT_BYTES, classify_references,
};

#[derive(Clone, Debug)]
struct Token {
    text: String,
    line: usize,
}

fn token_regex() -> &'static Regex {
    static TOKEN: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(
            r#"//[^\n]*|/\*[\s\S]*?(?:\*/|$)|'''[\s\S]*?(?:'''|$)|"""[\s\S]*?(?:"""|$)|'(?:\\.|[^'\\\n])*'|"(?:\\.|[^"\\\n])*"|[A-Za-z_][A-Za-z0-9_]*|\S"#,
        )
        .expect("jenkins token regex")
    });
    &TOKEN
}

fn tokenize(contents: &str) -> Vec<Token> {
    let mut tokens = Vec::new();
    let mut line = 1usize;
    let mut offset = 0usize;
    for matched in token_regex().find_iter(contents) {
        let start = matched.start();
        while offset < start {
            if contents.as_bytes()[offset] == b'\n' {
                line += 1;
            }
            offset += 1;
        }
        let text = matched.as_str();
        if !text.starts_with("//") && !text.starts_with("/*") {
            tokens.push(Token {
                text: text.to_owned(),
                line,
            });
        }
    }
    tokens
}

fn quoted_content(text: &str) -> Option<&str> {
    for quote in ["'''", "\"\"\"", "'", "\""] {
        if text.len() >= quote.len() * 2 && text.starts_with(quote) && text.ends_with(quote) {
            return Some(&text[quote.len()..text.len() - quote.len()]);
        }
    }
    None
}

fn literal(tokens: &[Token], index: usize) -> Option<CiReference> {
    let token = tokens.get(index)?;
    let value = quoted_content(&token.text)?;
    let value = if tokens.get(index + 1).is_some_and(|next| next.text == "+") {
        format!("{value}$")
    } else {
        value.to_owned()
    };
    Some(CiReference {
        value,
        line: token.line,
        image: None,
    })
}

fn block_images(tokens: &[Token], open: usize) -> Vec<CiReference> {
    let mut images = Vec::new();
    let mut depth = 0i64;
    for index in open..tokens.len() {
        let text = tokens[index].text.as_str();
        if text == "{" {
            depth += 1;
        } else if text == "}" {
            depth -= 1;
            if depth == 0 {
                break;
            }
        } else if text == "image" {
            let target = if tokens.get(index + 1).is_some_and(|next| next.text == "(") {
                index + 2
            } else {
                index + 1
            };
            if let Some(found) = literal(tokens, target) {
                images.push(found);
            }
        }
    }
    images
}

fn docker_images(tokens: &[Token], index: usize) -> Vec<CiReference> {
    let next = tokens.get(index + 1).map(|token| token.text.as_str());
    if next == Some("{") {
        return block_images(tokens, index + 1);
    }
    let call = next == Some(".")
        && tokens.get(index + 2).map(|token| token.text.as_str()) == Some("image")
        && tokens.get(index + 3).map(|token| token.text.as_str()) == Some("(");
    if !call
        && tokens
            .get(index.wrapping_sub(1))
            .map(|token| token.text.as_str())
            != Some("{")
    {
        return Vec::new();
    }
    let target = if call { index + 4 } else { index + 1 };
    literal(tokens, target).into_iter().collect()
}

/// Reads a Jenkinsfile as text. Groovy is never evaluated.
pub fn parse_jenkinsfile(contents: &str) -> CiParseResult {
    if contents.len() > MAXIMUM_INPUT_BYTES {
        return CiParseResult::empty();
    }
    let tokens = tokenize(contents);
    let mut references = Vec::new();
    for (index, token) in tokens.iter().enumerate() {
        if token.text == "docker" {
            references.extend(docker_images(&tokens, index));
        }
    }
    classify_references(&references)
}
