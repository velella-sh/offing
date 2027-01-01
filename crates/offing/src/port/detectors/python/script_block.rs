//! Port of `src/detectors/python/script-block.ts`.

use serde::Serialize;

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ScriptLine {
    pub index: usize,
    pub prefix: String,
    pub toml: String,
}

pub fn script_block(source: &str) -> Option<Vec<ScriptLine>> {
    let lines: Vec<&str> = source
        .split('\n')
        .map(|line| line.trim_end_matches('\r'))
        .collect();
    let mut blocks: Vec<Vec<ScriptLine>> = Vec::new();
    let mut start = 0usize;
    while start < lines.len() {
        if lines[start] != "# /// script" {
            start += 1;
            continue;
        }
        let mut end: Option<usize> = None;
        let mut next = start + 1;
        while next < lines.len() {
            let line = lines[next];
            if !(line.starts_with("# ") || line == "#") {
                break;
            }
            if line == "# ///" {
                end = Some(next);
            }
            next += 1;
        }
        let Some(end) = end else {
            start += 1;
            continue;
        };
        let block = (start + 1..end)
            .map(|index| {
                let line = lines[index];
                let prefix = if line.starts_with("# ") { "# " } else { "#" };
                ScriptLine {
                    index,
                    prefix: prefix.to_owned(),
                    toml: line[prefix.len()..].to_owned(),
                }
            })
            .collect();
        blocks.push(block);
        start = end + 1;
    }
    if blocks.len() == 1 {
        blocks.into_iter().next()
    } else {
        None
    }
}

pub fn script_toml(block: &[ScriptLine]) -> String {
    let Some(max) = block.iter().map(|line| line.index).max() else {
        return String::new();
    };
    let mut lines = vec![String::new(); max + 1];
    for line in block {
        lines[line.index] = line.toml.clone();
    }
    lines.join("\n")
}
