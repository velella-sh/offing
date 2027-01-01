//! A deterministic approximation of the ICU root collation used by `String.prototype.localeCompare`.

use std::cmp::Ordering;
use std::collections::HashMap;
use std::sync::LazyLock;

const COLLATION: &str = "_-,;:!?.'\"()[]{}@*/\\&#%`^+<=>|~$0123456789abcdefghijklmnopqrstuvwxyz";

// shortcut: no ICU collation dependency; precomposed Latin, compatibility ligatures and width
// forms, canonical combining marks, case, and common symbols are ranked; other scripts order by
// lowercase code point until a real collator is added.
const LATIN_TABLE: &str = concat!(
    "À:a:2,Á:a:1,Â:a:4,Ã:a:14,Ä:a:8,Å:a:6,Ç:c:19,È:e:2,É:e:1,Ê:e:4,Ë:e:8,Ì:i:2,Í:i:1,Î:i:4,Ï:i:8,Ñ:n:14,Ò:o:2,Ó:o:1",
    ",Ô:o:4,Õ:o:14,Ö:o:8,Ù:u:2,Ú:u:1,Û:u:4,Ü:u:8,Ý:y:1,à:a:2,á:a:1,â:a:4,ã:a:14,ä:a:8,å:a:6,ç:c:19,è:e:2,é:e:1,ê:e:",
    "4,ë:e:8,ì:i:2,í:i:1,î:i:4,ï:i:8,ñ:n:14,ò:o:2,ó:o:1,ô:o:4,õ:o:14,ö:o:8,ù:u:2,ú:u:1,û:u:4,ü:u:8,ý:y:1,ÿ:y:8,Ā:a:",
    "22,ā:a:22,Ă:a:3,ă:a:3,Ą:a:20,ą:a:20,Ć:c:1,ć:c:1,Ĉ:c:4,ĉ:c:4,Ċ:c:16,ċ:c:16,Č:c:5,č:c:5,Ď:d:5,ď:d:5,Ē:e:22,ē:e:2",
    "2,Ĕ:e:3,ĕ:e:3,Ė:e:16,ė:e:16,Ę:e:20,ę:e:20,Ě:e:5,ě:e:5,Ĝ:g:4,ĝ:g:4,Ğ:g:3,ğ:g:3,Ġ:g:16,ġ:g:16,Ģ:g:19,ģ:g:19,Ĥ:h:",
    "4,ĥ:h:4,Ĩ:i:14,ĩ:i:14,Ī:i:22,ī:i:22,Ĭ:i:3,ĭ:i:3,Į:i:20,į:i:20,İ:i:16,Ĵ:j:4,ĵ:j:4,Ķ:k:19,ķ:k:19,Ĺ:l:1,ĺ:l:1,Ļ:l",
    ":19,ļ:l:19,Ľ:l:5,ľ:l:5,Ń:n:1,ń:n:1,Ņ:n:19,ņ:n:19,Ň:n:5,ň:n:5,Ō:o:22,ō:o:22,Ŏ:o:3,ŏ:o:3,Ő:o:13,ő:o:13,Ŕ:r:1,ŕ:r",
    ":1,Ŗ:r:19,ŗ:r:19,Ř:r:5,ř:r:5,Ś:s:1,ś:s:1,Ŝ:s:4,ŝ:s:4,Ş:s:19,ş:s:19,Š:s:5,š:s:5,Ţ:t:19,ţ:t:19,Ť:t:5,ť:t:5,Ũ:u:1",
    "4,ũ:u:14,Ū:u:22,ū:u:22,Ŭ:u:3,ŭ:u:3,Ů:u:6,ů:u:6,Ű:u:13,ű:u:13,Ų:u:20,ų:u:20,Ŵ:w:4,ŵ:w:4,Ŷ:y:4,ŷ:y:4,Ÿ:y:8,Ź:z:1",
    ",ź:z:1,Ż:z:16,ż:z:16,Ž:z:5,ž:z:5,Ơ:o:25,ơ:o:25,Ư:u:25,ư:u:25,Ǎ:a:5,ǎ:a:5,Ǐ:i:5,ǐ:i:5,Ǒ:o:5,ǒ:o:5,Ǔ:u:5,ǔ:u:5,Ǖ",
    ":u:12,ǖ:u:12,Ǘ:u:9,ǘ:u:9,Ǚ:u:11,ǚ:u:11,Ǜ:u:10,ǜ:u:10,Ǟ:a:12,ǟ:a:12,Ǡ:a:17,ǡ:a:17,Ǧ:g:5,ǧ:g:5,Ǩ:k:5,ǩ:k:5,Ǫ:o:2",
    "0,ǫ:o:20,Ǭ:o:21,ǭ:o:21,ǰ:j:5,Ǵ:g:1,ǵ:g:1,Ǹ:n:2,ǹ:n:2,Ǻ:a:7,ǻ:a:7,Ȁ:a:23,ȁ:a:23,Ȃ:a:24,ȃ:a:24,Ȅ:e:23,ȅ:e:23,Ȇ:e",
    ":24,ȇ:e:24,Ȉ:i:23,ȉ:i:23,Ȋ:i:24,ȋ:i:24,Ȍ:o:23,ȍ:o:23,Ȏ:o:24,ȏ:o:24,Ȑ:r:23,ȑ:r:23,Ȓ:r:24,ȓ:r:24,Ȕ:u:23,ȕ:u:23,Ȗ",
    ":u:24,ȗ:u:24,Ș:s:26,ș:s:26,Ț:t:26,ț:t:26,Ȟ:h:5,ȟ:h:5,Ȧ:a:16,ȧ:a:16,Ȩ:e:19,ȩ:e:19,Ȫ:o:12,ȫ:o:12,Ȭ:o:15,ȭ:o:15,Ȯ",
    ":o:16,ȯ:o:16,Ȱ:o:17,ȱ:o:17,Ȳ:y:22,ȳ:y:22"
);

static LATIN: LazyLock<HashMap<char, (char, u32)>> = LazyLock::new(|| {
    LATIN_TABLE
        .split(',')
        .filter_map(|entry| {
            let mut parts = entry.split(':');
            let character = parts.next()?.chars().next()?;
            let base = parts.next()?.chars().next()?;
            let rank = parts.next()?.parse().ok()?;
            Some((character, (base, rank)))
        })
        .collect()
});

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Form {
    Plain,
    Fullwidth,
    Circled,
    Superscript,
    Subscript,
    Ligature,
}

fn compatibility_decomposition(character: char) -> Option<(Vec<char>, Option<u32>, Form)> {
    if ('\u{FF01}'..='\u{FF5E}').contains(&character) {
        let ascii = char::from_u32(character as u32 - 0xFEE0)?;
        return Some((vec![ascii], None, Form::Fullwidth));
    }
    if character == '\u{3000}' {
        return Some((vec![' '], None, Form::Fullwidth));
    }
    let lowercase = character.to_lowercase().next()?;
    let (bases, form) = match lowercase {
        '¹' => (vec!['1'], Form::Superscript),
        '²' => (vec!['2'], Form::Superscript),
        '³' => (vec!['3'], Form::Superscript),
        '⁰' => (vec!['0'], Form::Superscript),
        '⁴'..='⁹' => (
            vec![char::from(b'4' + (lowercase as u32 - '⁴' as u32) as u8)],
            Form::Superscript,
        ),
        '₀'..='₉' => (
            vec![char::from(b'0' + (lowercase as u32 - '₀' as u32) as u8)],
            Form::Subscript,
        ),
        '⓪' => (vec!['0'], Form::Circled),
        '①'..='⑳' => {
            let value = lowercase as u32 - '①' as u32 + 1;
            (value.to_string().chars().collect(), Form::Circled)
        }
        '\u{0660}'..='\u{0669}' => (
            vec![char::from(b'0' + (lowercase as u32 - 0x0660) as u8)],
            Form::Plain,
        ),
        '\u{06F0}'..='\u{06F9}' => (
            vec![char::from(b'0' + (lowercase as u32 - 0x06F0) as u8)],
            Form::Plain,
        ),
        'ﬀ' => (vec!['f', 'f'], Form::Ligature),
        'ﬁ' => (vec!['f', 'i'], Form::Ligature),
        'ﬂ' => (vec!['f', 'l'], Form::Ligature),
        'ﬃ' => (vec!['f', 'f', 'i'], Form::Ligature),
        'ﬄ' => (vec!['f', 'f', 'l'], Form::Ligature),
        'ﬅ' | 'ﬆ' => (vec!['s', 't'], Form::Ligature),
        'ĳ' => (vec!['i', 'j'], Form::Ligature),
        // These letters differ from their expansions at the accent level.
        'æ' => return Some((vec!['a', 'e'], Some(30), Form::Plain)),
        'œ' => return Some((vec!['o', 'e'], Some(30), Form::Plain)),
        'ß' => return Some((vec!['s', 's'], Some(30), Form::Plain)),
        'ø' => return Some((vec!['o'], Some(18), Form::Plain)),
        'ł' => return Some((vec!['l'], Some(27), Form::Plain)),
        'đ' => return Some((vec!['d'], Some(27), Form::Plain)),
        'ð' => return Some((vec!['d'], Some(28), Form::Plain)),
        'ı' => return Some((vec!['i'], Some(27), Form::Plain)),
        'ŋ' => return Some((vec!['n'], Some(27), Form::Plain)),
        'ŧ' => return Some((vec!['t'], Some(27), Form::Plain)),
        'ħ' => return Some((vec!['h'], Some(27), Form::Plain)),
        'ə' => return Some((vec!['e'], Some(27), Form::Plain)),
        _ => return None,
    };
    Some((bases, None, form))
}

fn ascii_weight(character: char) -> Option<u32> {
    if character == ' ' {
        return Some(32);
    }
    if matches!(character, '\t' | '\n' | '\r') {
        return Some(character as u32);
    }
    let lower = character.to_ascii_lowercase();
    COLLATION
        .find(lower)
        .map(|index| 1_000 + (index as u32) * 10)
}

const HALFWIDTH_KATAKANA_BASES: &str = "ヲァィゥェォャュョッーアイウエオカキクケコサシスセソタチツテトナニヌネノハヒフヘホマミムメモヤユヨラリルレロワン";

fn halfwidth_katakana_base(character: char) -> Option<char> {
    let code = character as u32;
    if !(0xFF66..=0xFF9D).contains(&code) {
        return None;
    }
    HALFWIDTH_KATAKANA_BASES
        .chars()
        .nth((code - 0xFF66) as usize)
}

fn kana_mark_weight(character: char) -> Option<u32> {
    // ICU root orders repeat and kana marks after symbols (1301) and before `$` (1310).
    let base = ascii_weight('~').unwrap_or(0) + 2;
    match character {
        '々' => Some(base),
        '〱' | '〲' => Some(base + 1),
        'ゝ' | 'ゞ' => Some(base + 2),
        'ー' | 'ｰ' => Some(base + 3),
        'ヽ' | 'ヾ' => Some(base + 4),
        _ => None,
    }
}

fn symbol_weight(character: char) -> Option<u32> {
    let code = character as u32;
    let symbol = matches!(
        code,
        0x00A9 | 0x00AE | 0x2000..=0x2BFF | 0x1F000..=0x1FAFF
    );
    if !symbol {
        return None;
    }
    let tilde = COLLATION.find('~')? as u32;
    Some(1_000 + tilde * 10 + 1)
}

fn combining_info(character: char) -> Option<(u8, u32)> {
    match character {
        '\u{0301}' => Some((230, 1)),
        '\u{0300}' => Some((230, 2)),
        '\u{0306}' => Some((230, 3)),
        '\u{0302}' => Some((230, 4)),
        '\u{030c}' => Some((230, 5)),
        '\u{030a}' => Some((230, 6)),
        '\u{0308}' => Some((230, 8)),
        '\u{030b}' => Some((230, 13)),
        '\u{0303}' => Some((230, 14)),
        '\u{0307}' => Some((230, 16)),
        '\u{0327}' => Some((202, 19)),
        '\u{0328}' => Some((202, 20)),
        '\u{0304}' => Some((230, 22)),
        '\u{030f}' => Some((230, 23)),
        '\u{0311}' => Some((230, 24)),
        '\u{031b}' => Some((216, 25)),
        '\u{0326}' => Some((202, 26)),
        _ => None,
    }
}

fn combining_class_for_rank(rank: u32) -> u8 {
    match rank {
        19 | 20 | 26 => 202,
        25 => 216,
        _ => 230,
    }
}

fn insert_combining_rank(marks: &mut Vec<u32>, rank: u32) {
    let class = combining_class_for_rank(rank);
    let mut index = marks.len();
    while index > 0 && combining_class_for_rank(marks[index - 1]) > class {
        index -= 1;
    }
    marks.insert(index, rank);
}

struct CollationKey {
    primary: Vec<u32>,
    secondary: Vec<Vec<u32>>,
    tertiary: Vec<(bool, Form)>,
}

fn push_collation_unit(
    key: &mut CollationKey,
    primary: u32,
    secondary: Vec<u32>,
    tertiary: (bool, Form),
) {
    key.primary.push(primary);
    key.secondary.push(secondary);
    key.tertiary.push(tertiary);
}

fn push_marks_unit(
    key: &mut CollationKey,
    primary: u32,
    marks: &[u32],
    tertiary: (bool, Form),
    pending: &mut Vec<u32>,
) {
    let mut secondary = std::mem::take(pending);
    for &mark in marks {
        insert_combining_rank(&mut secondary, mark);
    }
    push_collation_unit(key, primary, secondary, tertiary);
}

fn collation_key(text: &str) -> CollationKey {
    let mut key = CollationKey {
        primary: Vec::new(),
        secondary: Vec::new(),
        tertiary: Vec::new(),
    };
    let mut pending_marks = Vec::new();
    for character in text.chars() {
        // Unicode canonical singletons order with their decomposition target under ICU root collation.
        let character = match character {
            '\u{2126}' => '\u{03A9}',
            '\u{212A}' => 'K',
            '\u{212B}' => '\u{00C5}',
            other => other,
        };
        if let Some((_, rank)) = combining_info(character) {
            if let Some(last) = key.secondary.last_mut() {
                insert_combining_rank(last, rank);
            } else {
                insert_combining_rank(&mut pending_marks, rank);
            }
            continue;
        }
        let upper = character.is_uppercase();
        let plain = (upper, Form::Plain);
        if let Some((bases, secondary, form)) = compatibility_decomposition(character) {
            let last = bases.len() - 1;
            for (index, base) in bases.into_iter().enumerate() {
                let (mark, form) = if index == last {
                    (secondary, form)
                } else {
                    (None, Form::Plain)
                };
                push_marks_unit(
                    &mut key,
                    ascii_weight(base).unwrap_or(0),
                    mark.as_slice(),
                    (upper, form),
                    &mut pending_marks,
                );
            }
            continue;
        }
        if let Some(weight) = kana_mark_weight(character) {
            let form = if character == 'ｰ' {
                Form::Fullwidth
            } else {
                Form::Plain
            };
            let marks: &[u32] = match character {
                '〱' | 'ゝ' | 'ヽ' => &[1],
                '〲' | 'ゞ' | 'ヾ' => &[2],
                _ => &[],
            };
            push_marks_unit(&mut key, weight, marks, (false, form), &mut pending_marks);
            continue;
        }
        if let Some(base) = halfwidth_katakana_base(character) {
            let lower = base.to_lowercase().next().unwrap_or(base);
            let primary = if lower.is_alphabetic() {
                200_000 + lower as u32
            } else {
                300_000 + base as u32
            };
            push_marks_unit(
                &mut key,
                primary,
                &[],
                (base.is_uppercase(), Form::Fullwidth),
                &mut pending_marks,
            );
            continue;
        }
        if let Some((base, rank)) = LATIN.get(&character).copied() {
            push_marks_unit(
                &mut key,
                ascii_weight(base).unwrap_or(0),
                &[rank],
                plain,
                &mut pending_marks,
            );
            continue;
        }
        if let Some(weight) = ascii_weight(character) {
            push_marks_unit(&mut key, weight, &[], plain, &mut pending_marks);
            continue;
        }
        if let Some(weight) = symbol_weight(character) {
            let mut secondary = std::mem::take(&mut pending_marks);
            secondary.push(character as u32);
            push_collation_unit(&mut key, weight, secondary, (false, Form::Plain));
            continue;
        }
        let lower = character.to_lowercase().next().unwrap_or(character);
        let primary = if lower.is_alphabetic() {
            200_000 + lower as u32
        } else {
            300_000 + character as u32
        };
        push_marks_unit(&mut key, primary, &[], plain, &mut pending_marks);
    }
    if !pending_marks.is_empty() {
        push_collation_unit(&mut key, 0, pending_marks, (false, Form::Plain));
    }
    key
}

/// `left.localeCompare(right)` with the baseline's root-collation order.
pub fn locale_compare(left: &str, right: &str) -> Ordering {
    let left = collation_key(left);
    let right = collation_key(right);
    left.primary
        .cmp(&right.primary)
        .then_with(|| left.secondary.cmp(&right.secondary))
        .then_with(|| left.tertiary.cmp(&right.tertiary))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sorted<'a>(values: &'a [&'a str]) -> Vec<&'a str> {
        let mut values = values.to_vec();
        values.sort_by(|left, right| locale_compare(left, right));
        values
    }

    #[test]
    fn matches_baseline_order_for_punctuation_case_and_latin_accents() {
        assert_eq!(
            sorted(&["a:b", "a_b", "a-ä", "a_z", "a-Ä", "aé"]),
            ["a_b", "a_z", "a-ä", "a-Ä", "a:b", "aé"]
        );
        assert_eq!(
            sorted(&["a", "A", "á", "Á", "à", "ä", "Ä", "ã", "æ", "b", "B"]),
            ["a", "A", "á", "Á", "à", "ä", "Ä", "ã", "æ", "b", "B"]
        );
        assert_eq!(
            sorted(&["npm.z", "npm.ä", "npm.é", "npm.a", "npm.α", "npm.中"]),
            ["npm.a", "npm.ä", "npm.é", "npm.z", "npm.α", "npm.中"]
        );
        assert_eq!(
            sorted(&["s", "ss", "ß", "st", "S", "SS"]),
            ["s", "S", "ss", "SS", "ß", "st"]
        );
        assert_eq!(
            sorted(&["😀", "~", "$", "1", "A"]),
            ["~", "😀", "$", "1", "A"]
        );
        assert_eq!(sorted(&["α", "Α", "а", "А"]), ["α", "Α", "а", "А"]);
    }

    #[test]
    fn matches_baseline_canonical_singleton_order() {
        assert_eq!(
            sorted(&["z", "Ω", "Ω", "ω", "Z"]),
            ["z", "Z", "ω", "Ω", "Ω"]
        );
        assert_eq!(
            sorted(&["Ω", "z", "_", "A", "中"]),
            ["_", "A", "z", "Ω", "中"]
        );
        assert_eq!(sorted(&["Å", "Å", "A"]), ["A", "Å", "Å"]);
        assert_eq!(sorted(&["K", "K"]), ["K", "K"]);
    }

    #[test]
    fn matches_baseline_halfwidth_katakana_and_cjk_order() {
        assert_eq!(sorted(&["ｱ", "ア", "中文"]), ["ア", "ｱ", "中文"]);
    }

    #[test]
    fn matches_baseline_prolonged_sound_mark_order() {
        assert_eq!(sorted(&["ｰ", "ｱ"]), ["ｰ", "ｱ"]);
        assert_eq!(
            sorted(&["ｰ", "ー", "ｱ", "ア", "中文", "z", "Ω", "~", "😀", "$"]),
            ["~", "😀", "ー", "ｰ", "$", "z", "Ω", "ア", "ｱ", "中文"]
        );
    }

    #[test]
    fn matches_baseline_kana_iteration_mark_order() {
        assert_eq!(sorted(&["ゝ", "ｰ"]), ["ゝ", "ｰ"]);
        assert_eq!(
            sorted(&["~", "$", "ヽ", "ヾ", "ｰ", "ー", "ゞ", "ゝ"]),
            ["~", "ゝ", "ゞ", "ー", "ｰ", "ヽ", "ヾ", "$"]
        );
        assert_eq!(
            sorted(&["かゝ", "かゞ", "かー", "かｰ", "カヽ", "カヾ"]),
            ["かゝ", "かゞ", "かー", "かｰ", "カヽ", "カヾ"]
        );
        assert_eq!(
            sorted(&[
                "ゝ/.java-version",
                "ゞ/.java-version",
                "ゝ/global.json",
                "ゞ/global.json",
                "ｰ/.java-version",
                "ｰ/global.json"
            ]),
            [
                "ゝ/.java-version",
                "ゞ/.java-version",
                "ゝ/global.json",
                "ゞ/global.json",
                "ｰ/.java-version",
                "ｰ/global.json"
            ]
        );
    }

    #[test]
    fn matches_baseline_repeat_mark_family_order() {
        assert_eq!(sorted(&["ゝ", "々"]), ["々", "ゝ"]);
        assert_eq!(
            sorted(&[
                "~", "😀", "$", "々", "〱", "〲", "ゝ", "ゞ", "ー", "ｰ", "ヽ", "ヾ"
            ]),
            [
                "~", "😀", "々", "〱", "〲", "ゝ", "ゞ", "ー", "ｰ", "ヽ", "ヾ", "$"
            ]
        );
        for repeat in ["々", "〱", "〲"] {
            for mark in ["ゝ", "ゞ", "ヽ", "ヾ"] {
                assert_eq!(locale_compare(repeat, mark), std::cmp::Ordering::Less);
                for suffix in ["/.java-version", "/global.json"] {
                    assert_eq!(
                        locale_compare(repeat, &format!("{mark}{suffix}")),
                        std::cmp::Ordering::Less
                    );
                }
            }
        }
        assert_eq!(
            sorted(&[
                "々/global.json",
                "〱/.java-version",
                "〱/global.json",
                "〲/.java-version",
                "〲/global.json"
            ]),
            [
                "々/global.json",
                "〱/.java-version",
                "〲/.java-version",
                "〱/global.json",
                "〲/global.json"
            ]
        );
    }

    #[test]
    fn matches_baseline_ligature_and_combining_mark_order() {
        assert_eq!(sorted(&["z", "ﬁ"]), ["ﬁ", "z"]);
        assert_eq!(
            sorted(&["z", "g", "fj", "ﬁ", "fi", "f"]),
            ["f", "fi", "ﬁ", "fj", "g", "z"]
        );
        assert_eq!(
            sorted(&["a\u{0308}\u{0301}", "a\u{0301}"]),
            ["a\u{0301}", "a\u{0308}\u{0301}"]
        );
        assert_eq!(
            sorted(&["a\u{0308}", "a\u{0308}\u{0301}"]),
            ["a\u{0308}", "a\u{0308}\u{0301}"]
        );
        assert_eq!(
            sorted(&["a\u{0301}b", "ab\u{0301}"]),
            ["ab\u{0301}", "a\u{0301}b"]
        );
    }
}
