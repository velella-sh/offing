//! Port of `src/detectors/java/xml.ts`.

use serde::Serialize;

pub const MAXIMUM_DEPTH: usize = 64;
pub const MAXIMUM_ELEMENTS: usize = 50_000;

pub(super) fn is_js_whitespace(character: char) -> bool {
    matches!(
        character,
        '\u{0009}'..='\u{000D}'
            | ' '
            | '\u{00A0}'
            | '\u{1680}'
            | '\u{2000}'..='\u{200A}'
            | '\u{2028}'
            | '\u{2029}'
            | '\u{202F}'
            | '\u{205F}'
            | '\u{3000}'
            | '\u{FEFF}'
    )
}

pub(super) fn js_trim(text: &str) -> &str {
    text.trim_matches(is_js_whitespace)
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct XmlElement {
    pub name: String,
    pub text: String,
    pub line: u64,
    pub children: Vec<XmlElement>,
}

struct Node {
    name: String,
    text: String,
    line: u64,
    children: Vec<usize>,
}

struct State {
    text: Vec<char>,
    index: usize,
    line: u64,
    elements: usize,
    stack: Vec<usize>,
    nodes: Vec<Node>,
    text_start: Vec<Option<u64>>,
}

fn find_chars(chars: &[char], needle: &[char], from: usize) -> Option<usize> {
    if needle.is_empty() || from > chars.len() || needle.len() > chars.len() - from {
        return None;
    }
    (from..=chars.len() - needle.len()).find(|&index| chars[index..index + needle.len()] == *needle)
}

fn advance(state: &mut State, to: usize) {
    let mut position = state.index;
    while position < to && position < state.text.len() {
        if state.text[position] == '\n' {
            state.line += 1;
        }
        position += 1;
    }
    state.index = to;
}

fn count_newlines(value: &str) -> u64 {
    value.chars().filter(|character| *character == '\n').count() as u64
}

fn read_text(state: &mut State, open: Option<usize>) -> bool {
    let Some(&current) = state.stack.last() else {
        return false;
    };
    let end = open.unwrap_or(state.text.len());
    let chunk: String = state.text[state.index..end].iter().collect();
    if chunk.contains('&') || chunk.contains('\0') {
        return false;
    }
    if js_trim(&chunk).is_empty() {
        return true;
    }
    if state.stack.len() == 1 {
        return false;
    }
    if state.text_start[current].is_none() {
        let trimmed = chunk.trim_start_matches(is_js_whitespace);
        let leading_units = chunk.encode_utf16().count() - trimmed.encode_utf16().count();
        // Count the prefix in UTF-16 units as JavaScript's slice does.
        let mut units = 0usize;
        let mut prefix = String::new();
        for character in chunk.chars() {
            let width = character.len_utf16();
            if units >= leading_units {
                break;
            }
            units += width;
            prefix.push(character);
        }
        state.text_start[current] = Some(state.line + count_newlines(&prefix));
    }
    state.nodes[current].text.push_str(&chunk);
    true
}

fn read_comment(state: &mut State) -> bool {
    let marker: Vec<char> = "-->".chars().collect();
    let Some(end) = find_chars(&state.text, &marker, state.index + 4) else {
        return false;
    };
    advance(state, end + 3);
    true
}

fn read_cdata(state: &mut State) -> bool {
    let marker: Vec<char> = "]]>".chars().collect();
    let Some(end) = find_chars(&state.text, &marker, state.index + 9) else {
        return false;
    };
    let data: String = state.text[state.index + 9..end].iter().collect();
    if !js_trim(&data).is_empty() {
        let Some(&current) = state.stack.last() else {
            return false;
        };
        if state.stack.len() == 1 {
            return false;
        }
        if state.text_start[current].is_none() {
            state.text_start[current] = Some(state.line);
        }
        state.nodes[current].text.push_str(&data);
    }
    advance(state, end + 3);
    true
}

fn read_processing_instruction(state: &mut State) -> bool {
    let marker: Vec<char> = "?>".chars().collect();
    let Some(end) = find_chars(&state.text, &marker, state.index + 2) else {
        return false;
    };
    advance(state, end + 2);
    true
}

fn read_close_tag(state: &mut State) -> bool {
    let Some(offset) = state.text[state.index..].iter().position(|c| *c == '>') else {
        return false;
    };
    let end = state.index + offset;
    let name: String = state.text[state.index + 2..end].iter().collect();
    let name = js_trim(&name).to_owned();
    let Some(closing) = state.stack.pop() else {
        return false;
    };
    if state.stack.is_empty() || state.nodes[closing].name != name {
        return false;
    }
    state.nodes[closing].text = js_trim(&state.nodes[closing].text).to_owned();
    state.nodes[closing].line = state.text_start[closing].unwrap_or(state.nodes[closing].line);
    advance(state, end + 1);
    true
}

fn tag_end(text: &[char], from: usize) -> Option<usize> {
    let mut quote: Option<char> = None;
    for (offset, character) in text.iter().enumerate().skip(from) {
        if let Some(active) = quote {
            if *character == active {
                quote = None;
            }
        } else if *character == '"' || *character == '\'' {
            quote = Some(*character);
        } else if *character == '>' {
            return Some(offset);
        } else if *character == '<' {
            return None;
        }
    }
    None
}

fn element_name(body: &[char]) -> Option<String> {
    let first = *body.first()?;
    if !(first.is_ascii_alphabetic() || first == '_') {
        return None;
    }
    let mut name = String::new();
    for character in body {
        if character.is_ascii_alphanumeric() || matches!(character, '_' | '.' | ':' | '-') {
            name.push(*character);
        } else {
            break;
        }
    }
    Some(name)
}

fn read_start_tag(state: &mut State) -> bool {
    let start = state.index;
    let Some(end) = tag_end(&state.text, start + 1) else {
        return false;
    };
    let body = &state.text[start + 1..end];
    let Some(name) = element_name(body) else {
        return false;
    };
    let self_closing = body.last() == Some(&'/');
    state.elements += 1;
    if state.elements > MAXIMUM_ELEMENTS || state.stack.len() > MAXIMUM_DEPTH {
        return false;
    }
    let Some(&parent) = state.stack.last() else {
        return false;
    };
    let index = state.nodes.len();
    state.nodes.push(Node {
        name,
        text: String::new(),
        line: state.line,
        children: Vec::new(),
    });
    state.text_start.push(None);
    state.nodes[parent].children.push(index);
    if !self_closing {
        state.stack.push(index);
    }
    advance(state, end + 1);
    true
}

fn read_markup(state: &mut State) -> bool {
    if starts_with(state, "<!--") {
        return read_comment(state);
    }
    if starts_with(state, "<![CDATA[") {
        return read_cdata(state);
    }
    if starts_with(state, "<?") {
        return read_processing_instruction(state);
    }
    if starts_with(state, "<!") {
        return false;
    }
    if starts_with(state, "</") {
        return read_close_tag(state);
    }
    read_start_tag(state)
}

fn starts_with(state: &State, marker: &str) -> bool {
    let marker: Vec<char> = marker.chars().collect();
    state.index + marker.len() <= state.text.len()
        && state.text[state.index..state.index + marker.len()] == marker[..]
}

fn build(nodes: &[Node], index: usize) -> XmlElement {
    let node = &nodes[index];
    XmlElement {
        name: node.name.clone(),
        text: node.text.clone(),
        line: node.line,
        children: node
            .children
            .iter()
            .map(|child| build(nodes, *child))
            .collect(),
    }
}

pub fn parse_xml(contents: &str) -> Option<XmlElement> {
    let text_string = contents.strip_prefix('\u{feff}').unwrap_or(contents);
    let mut state = State {
        text: text_string.chars().collect(),
        index: 0,
        line: 1,
        elements: 0,
        stack: vec![0],
        nodes: vec![Node {
            name: "#document".to_owned(),
            text: String::new(),
            line: 1,
            children: Vec::new(),
        }],
        text_start: vec![None],
    };

    while state.index < state.text.len() {
        let open = state.text[state.index..]
            .iter()
            .position(|character| *character == '<')
            .map(|offset| state.index + offset);
        if !read_text(&mut state, open) {
            return None;
        }
        let Some(open) = open else {
            break;
        };
        advance(&mut state, open);
        if !read_markup(&mut state) {
            return None;
        }
    }
    if state.stack.len() != 1 || state.nodes[0].children.len() != 1 {
        return None;
    }
    let root = state.nodes[0].children[0];
    Some(build(&state.nodes, root))
}

pub fn child<'a>(element: &'a XmlElement, name: &str) -> Option<&'a XmlElement> {
    element
        .children
        .iter()
        .find(|candidate| candidate.name == name)
}

pub fn children<'a>(element: &'a XmlElement, name: &str) -> Vec<&'a XmlElement> {
    element
        .children
        .iter()
        .filter(|candidate| candidate.name == name)
        .collect()
}
