//! Port of `src/detectors/dotnet/msbuild-xml.ts`.

use indexmap::IndexMap;
use regex::Regex;
use std::sync::LazyLock;

pub const MAXIMUM_INPUT_BYTES: usize = 1024 * 1024;
const MAXIMUM_DEPTH: usize = 64;
const MAXIMUM_ELEMENTS: usize = 20_000;

static END_TAG: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^</([^\x09-\x0D\x20\x{00A0}\x{1680}\x{2000}-\x{200A}\x{2028}\x{2029}\x{202F}\x{205F}\x{3000}\x{FEFF}>/]+)[\x09-\x0D\x20\x{00A0}\x{1680}\x{2000}-\x{200A}\x{2028}\x{2029}\x{202F}\x{205F}\x{3000}\x{FEFF}]*>")
        .expect("end tag")
});
static START_NAME: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"^<([A-Za-z_][^\x09-\x0D\x20\x{00A0}\x{1680}\x{2000}-\x{200A}\x{2028}\x{2029}\x{202F}\x{205F}\x{3000}\x{FEFF}=/>]*)",
    )
    .expect("start name")
});
static ATTRIBUTE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r#"^([^\x09-\x0D\x20\x{00A0}\x{1680}\x{2000}-\x{200A}\x{2028}\x{2029}\x{202F}\x{205F}\x{3000}\x{FEFF}=/>]+)[\x09-\x0D\x20\x{00A0}\x{1680}\x{2000}-\x{200A}\x{2028}\x{2029}\x{202F}\x{205F}\x{3000}\x{FEFF}]*=[\x09-\x0D\x20\x{00A0}\x{1680}\x{2000}-\x{200A}\x{2028}\x{2029}\x{202F}\x{205F}\x{3000}\x{FEFF}]*(?:"([^"]*)"|'([^']*)')"#,
    )
    .expect("attribute")
});

#[derive(Clone, Debug, PartialEq)]
pub struct XmlAttribute {
    pub value: String,
    pub line: u64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct XmlElement {
    pub name: String,
    pub line: u64,
    pub attributes: IndexMap<String, XmlAttribute>,
    pub text: String,
    pub children: Vec<XmlElement>,
}

struct Node {
    name: String,
    line: u64,
    attributes: IndexMap<String, XmlAttribute>,
    text: String,
    children: Vec<usize>,
    parent: Option<usize>,
}

struct Reader {
    text: Vec<u16>,
    position: usize,
    line: u64,
    count: usize,
    root: Option<usize>,
    current: Option<usize>,
    nodes: Vec<Node>,
}

fn is_js_whitespace(character: char) -> bool {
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

fn decode(text: &str) -> String {
    let mut output = String::new();
    let chars: Vec<char> = text.chars().collect();
    let mut index = 0;
    while index < chars.len() {
        if chars[index] == '&' {
            let rest: String = chars[index..].iter().take(6).collect();
            let replacement = if rest.starts_with("&lt;") {
                Some(("<", 4))
            } else if rest.starts_with("&gt;") {
                Some((">", 4))
            } else if rest.starts_with("&amp;") {
                Some(("&", 5))
            } else if rest.starts_with("&quot;") {
                Some(("\"", 6))
            } else if rest.starts_with("&apos;") {
                Some(("'", 6))
            } else {
                None
            };
            if let Some((value, length)) = replacement {
                output.push_str(value);
                index += length;
                continue;
            }
        }
        output.push(chars[index]);
        index += 1;
    }
    output
}

fn starts_with(text: &[u16], position: usize, marker: &str) -> bool {
    for (index, unit) in (position..).zip(marker.encode_utf16()) {
        if text.get(index) != Some(&unit) {
            return false;
        }
    }
    true
}

fn find_marker(text: &[u16], marker: &str, from: usize) -> Option<usize> {
    let needle: Vec<u16> = marker.encode_utf16().collect();
    if needle.is_empty() || from > text.len() || needle.len() > text.len() - from {
        return None;
    }
    (from..=text.len() - needle.len())
        .find(|&index| text[index..index + needle.len()] == needle[..])
}

impl Reader {
    fn slice(&self, start: usize, end: usize) -> String {
        String::from_utf16_lossy(&self.text[start..end])
    }

    fn advance(&mut self, to: usize) {
        let mut index = self.position;
        while index < to && index < self.text.len() {
            if self.text[index] == u16::from(b'\n') {
                self.line += 1;
            }
            index += 1;
        }
        self.position = to.min(self.text.len());
    }

    fn closing(&mut self, marker: &str) -> Option<usize> {
        let end = find_marker(&self.text, marker, self.position)?;
        Some(end + marker.encode_utf16().count())
    }

    fn read(&mut self) -> Option<usize> {
        self.scan()?;
        if self.current.is_some() || self.root.is_none() {
            return None;
        }
        self.root
    }

    fn scan(&mut self) -> Option<()> {
        while self.position < self.text.len() {
            let open = self.text[self.position..]
                .iter()
                .position(|unit| *unit == u16::from(b'<'))
                .map(|offset| self.position + offset);
            let Some(open) = open else {
                let rest = self.slice(self.position, self.text.len());
                self.add_text(&rest)?;
                self.advance(self.text.len());
                break;
            };
            let between = self.slice(self.position, open);
            self.add_text(&between)?;
            self.advance(open);
            self.read_markup()?;
        }
        Some(())
    }

    fn read_markup(&mut self) -> Option<()> {
        if starts_with(&self.text, self.position, "<!--") {
            let to = self.closing("-->")?;
            self.advance(to);
        } else if starts_with(&self.text, self.position, "<![CDATA[") {
            self.read_cdata()?;
        } else if starts_with(&self.text, self.position, "<?") {
            let to = self.closing("?>")?;
            self.advance(to);
        } else if starts_with(&self.text, self.position, "<!") {
            let to = self.closing(">")?;
            self.advance(to);
        } else if starts_with(&self.text, self.position, "</") {
            self.read_end_tag()?;
        } else {
            self.read_start_tag()?;
        }
        Some(())
    }

    fn read_cdata(&mut self) -> Option<()> {
        let end = find_marker(&self.text, "]]>", self.position)?;
        let current = self.current?;
        let data = self.slice(self.position + 9, end);
        let combined = format!("{}{data}", self.nodes[current].text);
        self.nodes[current].text = js_trim(&combined).to_owned();
        self.advance(end + 3);
        Some(())
    }

    fn read_end_tag(&mut self) -> Option<()> {
        let end = (self.position + 512).min(self.text.len());
        let window = self.slice(self.position, end);
        let captures = END_TAG.captures(&window)?;
        let name = captures.get(1)?.as_str();
        let current = self.current?;
        if self.nodes[current].name != name {
            return None;
        }
        self.current = self.nodes[current].parent;
        let length = captures.get(0)?.as_str().encode_utf16().count();
        self.advance(self.position + length);
        Some(())
    }

    fn read_start_tag(&mut self) -> Option<()> {
        let end = (self.position + 512).min(self.text.len());
        let window = self.slice(self.position, end);
        let captures = START_NAME.captures(&window)?;
        let name = captures.get(1)?.as_str().to_owned();
        self.count += 1;
        if self.count > MAXIMUM_ELEMENTS {
            return None;
        }
        let index = self.nodes.len();
        self.nodes.push(Node {
            name,
            line: self.line,
            attributes: IndexMap::new(),
            text: String::new(),
            children: Vec::new(),
            parent: self.current,
        });
        let length = captures.get(0)?.as_str().encode_utf16().count();
        self.advance(self.position + length);
        let self_closing = self.read_attributes(index)?;
        self.attach(index, self_closing)
    }

    fn read_attributes(&mut self, index: usize) -> Option<bool> {
        loop {
            let view_end = (self.position + 4096).min(self.text.len());
            let mut whitespace = 0usize;
            for unit in &self.text[self.position..view_end] {
                let is_space = char::from_u32(u32::from(*unit)).is_some_and(is_js_whitespace);
                if is_space {
                    whitespace += 1;
                } else {
                    break;
                }
            }
            self.advance(self.position + whitespace);
            if starts_with(&self.text, self.position, "/>") {
                self.advance(self.position + 2);
                return Some(true);
            }
            if self.text.get(self.position) == Some(&u16::from(b'>')) {
                self.advance(self.position + 1);
                return Some(false);
            }
            self.read_attribute(index)?;
        }
    }

    fn read_attribute(&mut self, index: usize) -> Option<()> {
        let end = (self.position + 4096).min(self.text.len());
        let window = self.slice(self.position, end);
        let captures = ATTRIBUTE.captures(&window)?;
        let matched = captures.get(0)?.as_str();
        let eq_offset = matched
            .encode_utf16()
            .take_while(|unit| *unit != u16::from(b'='))
            .count();
        let mut newlines = 0u64;
        for unit in self.text.iter().skip(self.position).take(eq_offset) {
            if *unit == u16::from(b'\n') {
                newlines += 1;
            }
        }
        let value_line = self.line + newlines;
        let key = captures.get(1)?.as_str().to_lowercase();
        if self.nodes[index].attributes.contains_key(&key) {
            return None;
        }
        let raw = captures
            .get(2)
            .or_else(|| captures.get(3))
            .map(|m| m.as_str())
            .unwrap_or("");
        self.nodes[index].attributes.insert(
            key,
            XmlAttribute {
                value: decode(raw),
                line: value_line,
            },
        );
        let length = matched.encode_utf16().count();
        self.advance(self.position + length);
        Some(())
    }

    fn attach(&mut self, index: usize, self_closing: bool) -> Option<()> {
        if let Some(current) = self.current {
            self.nodes[current].children.push(index);
        } else if self.root.is_some() {
            return None;
        } else {
            self.root = Some(index);
        }
        if self_closing {
            return Some(());
        }
        self.current = Some(index);
        let mut depth = 0usize;
        let mut walker = Some(index);
        while let Some(node) = walker {
            depth += 1;
            walker = self.nodes[node].parent;
        }
        if depth > MAXIMUM_DEPTH {
            return None;
        }
        Some(())
    }

    fn add_text(&mut self, value: &str) -> Option<()> {
        let Some(current) = self.current else {
            if !js_trim(value).is_empty() {
                return None;
            }
            return Some(());
        };
        let combined = format!("{}{}", self.nodes[current].text, decode(value));
        self.nodes[current].text = js_trim(&combined).to_owned();
        Some(())
    }
}

fn build(nodes: &[Node], index: usize) -> XmlElement {
    let node = &nodes[index];
    XmlElement {
        name: node.name.clone(),
        line: node.line,
        attributes: node.attributes.clone(),
        text: node.text.clone(),
        children: node
            .children
            .iter()
            .map(|child| build(nodes, *child))
            .collect(),
    }
}

pub fn read_xml(contents: &str) -> Option<XmlElement> {
    if contents.len() > MAXIMUM_INPUT_BYTES {
        return None;
    }
    let text = contents.strip_prefix('\u{feff}').unwrap_or(contents);
    let mut reader = Reader {
        text: text.encode_utf16().collect(),
        position: 0,
        line: 1,
        count: 0,
        root: None,
        current: None,
        nodes: Vec::new(),
    };
    let root = reader.read()?;
    Some(build(&reader.nodes, root))
}
