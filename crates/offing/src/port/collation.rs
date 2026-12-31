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

fn compatibility_decomposition(character: char) -> Option<(Vec<char>, Vec<Vec<u32>>)> {
    if ('\u{FF01}'..='\u{FF5E}').contains(&character) {
        let ascii = char::from_u32(character as u32 - 0xFEE0)?;
        return Some((vec![ascii], vec![vec![0]]));
    }
    if character == '\u{3000}' {
        return Some((vec![' '], vec![vec![0]]));
    }
    let lowercase = character.to_lowercase().next().unwrap_or(character);
    match lowercase {
        '¹' => Some((vec!['1'], vec![vec![0]])),
        '²' => Some((vec!['2'], vec![vec![0]])),
        '³' => Some((vec!['3'], vec![vec![0]])),
        '⁰' => Some((vec!['0'], vec![vec![0]])),
        '⁴'..='⁹' => Some((
            vec![char::from(b'0' + (lowercase as u32 - 0x2074 + 4) as u8)],
            vec![vec![0]],
        )),
        '₀'..='₉' => Some((
            vec![char::from(b'0' + (lowercase as u32 - 0x2080) as u8)],
            vec![vec![0]],
        )),
        '⓪' => Some((vec!['0'], vec![vec![0]])),
        '①'..='⑨' => Some((
            vec![char::from(b'1' + (lowercase as u32 - 0x2460) as u8)],
            vec![vec![0]],
        )),
        '⑩'..='⑳' => {
            let value = lowercase as u32 - 0x2460 + 1;
            let bases = value.to_string().chars().collect::<Vec<_>>();
            let mut marks = vec![Vec::new(); bases.len()];
            if let Some(last) = marks.last_mut() {
                last.push(0);
            }
            Some((bases, marks))
        }
        '\u{0660}'..='\u{0669}' => Some((
            vec![char::from(b'0' + (lowercase as u32 - 0x0660) as u8)],
            vec![vec![]],
        )),
        '\u{06F0}'..='\u{06F9}' => Some((
            vec![char::from(b'0' + (lowercase as u32 - 0x06F0) as u8)],
            vec![vec![]],
        )),
        'æ' => Some((vec!['a', 'e'], vec![vec![], vec![0]])),
        'œ' => Some((vec!['o', 'e'], vec![vec![], vec![0]])),
        'ß' => Some((vec!['s', 's'], vec![vec![], vec![0]])),
        'ﬀ' => Some((vec!['f', 'f'], vec![vec![], vec![0]])),
        'ﬁ' => Some((vec!['f', 'i'], vec![vec![], vec![0]])),
        'ﬂ' => Some((vec!['f', 'l'], vec![vec![], vec![0]])),
        'ﬃ' => Some((vec!['f', 'f', 'i'], vec![vec![], vec![], vec![0]])),
        'ﬄ' => Some((vec!['f', 'f', 'l'], vec![vec![], vec![], vec![0]])),
        'ﬅ' | 'ﬆ' => Some((vec!['s', 't'], vec![vec![], vec![0]])),
        'ĳ' => Some((vec!['i', 'j'], vec![vec![], vec![0]])),
        'ø' => Some((vec!['o'], vec![vec![18]])),
        'ł' => Some((vec!['l'], vec![vec![27]])),
        'đ' => Some((vec!['d'], vec![vec![27]])),
        'ð' => Some((vec!['d'], vec![vec![28]])),
        'ı' => Some((vec!['i'], vec![vec![27]])),
        'ŋ' => Some((vec!['n'], vec![vec![27]])),
        'ŧ' => Some((vec!['t'], vec![vec![27]])),
        'ħ' => Some((vec!['h'], vec![vec![27]])),
        'ə' => Some((vec!['e'], vec![vec![27]])),
        _ => None,
    }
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
    Some(1_000 + tilde * 10 + 5)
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
    tertiary: Vec<u32>,
}

fn push_collation_unit(key: &mut CollationKey, primary: u32, secondary: Vec<u32>, tertiary: u32) {
    key.primary.push(primary);
    key.secondary.push(secondary);
    key.tertiary.push(tertiary);
}

fn push_marks_unit(
    key: &mut CollationKey,
    primary: u32,
    marks: &[u32],
    tertiary: u32,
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
        if let Some((_, rank)) = combining_info(character) {
            if let Some(last) = key.secondary.last_mut() {
                insert_combining_rank(last, rank);
            } else {
                insert_combining_rank(&mut pending_marks, rank);
            }
            continue;
        }
        let upper = u32::from(character.is_uppercase());
        if let Some((bases, marks)) = compatibility_decomposition(character) {
            for (base, mark_list) in bases.into_iter().zip(marks) {
                push_marks_unit(
                    &mut key,
                    ascii_weight(base).unwrap_or(0),
                    &mark_list,
                    upper,
                    &mut pending_marks,
                );
            }
            continue;
        }
        if let Some((base, rank)) = LATIN.get(&character).copied() {
            push_marks_unit(
                &mut key,
                ascii_weight(base).unwrap_or(0),
                &[rank],
                upper,
                &mut pending_marks,
            );
            continue;
        }
        if let Some(weight) = ascii_weight(character) {
            push_marks_unit(&mut key, weight, &[], upper, &mut pending_marks);
            continue;
        }
        if let Some(weight) = symbol_weight(character) {
            let mut secondary = std::mem::take(&mut pending_marks);
            secondary.push(character as u32);
            push_collation_unit(&mut key, weight, secondary, 0);
            continue;
        }
        let lower = character.to_lowercase().next().unwrap_or(character);
        let primary = if lower.is_alphabetic() {
            200_000 + lower as u32
        } else {
            300_000 + character as u32
        };
        push_marks_unit(&mut key, primary, &[], upper, &mut pending_marks);
    }
    if !pending_marks.is_empty() {
        push_collation_unit(&mut key, 0, pending_marks, 0);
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
