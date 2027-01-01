//! Port of `src/detectors/container/rpmdb.ts`.

use serde::{Deserialize, Serialize};

pub const MAXIMUM_PAGES: usize = 65_536;
pub const MAXIMUM_PAYLOAD: u64 = 16 * 1024 * 1024;
const TAG_NAME: u32 = 1000;
const TAG_VERSION: u32 = 1001;
const TAG_RELEASE: u32 = 1002;
const TAG_ARCH: u32 = 1022;
const TAG_MODULARITY_LABEL: u32 = 5096;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RpmPackage {
    pub name: String,
    pub version: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub arch: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stream: Option<String>,
}

struct Database<'a> {
    data: &'a [u8],
    page_size: usize,
    usable: usize,
}

fn read_u8(data: &[u8], at: usize) -> Option<u8> {
    data.get(at).copied()
}

fn read_u16(data: &[u8], at: usize) -> Option<u16> {
    let bytes = data.get(at..at.checked_add(2)?)?;
    Some(u16::from_be_bytes([bytes[0], bytes[1]]))
}

fn read_u32(data: &[u8], at: usize) -> Option<u32> {
    let bytes = data.get(at..at.checked_add(4)?)?;
    Some(u32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
}

fn varint(page: &[u8], at: usize) -> Option<(u64, usize)> {
    let mut value: u64 = 0;
    for index in 0..9usize {
        let byte = read_u8(page, at.checked_add(index)?)?;
        let multiplier = if index == 8 { 256 } else { 128 };
        let addition = if index == 8 { byte } else { byte & 0x7f };
        value = value
            .saturating_mul(multiplier)
            .saturating_add(u64::from(addition));
        if index == 8 || byte < 0x80 {
            return Some((value, at + index + 1));
        }
    }
    Some((value, at + 9))
}

fn page<'a>(database: &'a Database, number: usize) -> &'a [u8] {
    let start = (number.saturating_sub(1)).saturating_mul(database.page_size);
    if start >= database.data.len() {
        return &[];
    }
    let end = number
        .saturating_mul(database.page_size)
        .min(database.data.len());
    &database.data[start..end]
}

fn payload(database: &Database, leaf: &[u8], at: usize) -> Option<Option<Vec<u8>>> {
    let (size, after_size) = varint(leaf, at)?;
    let (_, start) = varint(leaf, after_size)?;
    if size > MAXIMUM_PAYLOAD {
        return Some(None);
    }
    let size = size as usize;
    let usable = database.usable;
    let most = usable.saturating_sub(35);
    let end = start.saturating_add(size);
    if size <= most {
        let slice = leaf.get(start..end).unwrap_or(&[]);
        return Some(Some(slice.to_vec()));
    }
    let least = (((usable.saturating_sub(12)) * 32) / 255).saturating_sub(23);
    let spill = least + ((size - least) % (usable.saturating_sub(4)).max(1));
    let local = if spill <= most { spill } else { least };
    let mut chunks = Vec::new();
    chunks.extend_from_slice(leaf.get(start..start.saturating_add(local)).unwrap_or(&[]));
    let mut next = read_u32(leaf, start.checked_add(local)?)? as usize;
    let mut remaining = size.saturating_sub(local);
    while remaining > 0 && next != 0 {
        let overflow = page(database, next);
        let take = remaining.min(usable.saturating_sub(4));
        if let Some(slice) = overflow.get(4..4usize.saturating_add(take)) {
            chunks.extend_from_slice(slice);
        }
        next = read_u32(overflow, 0)? as usize;
        remaining = remaining.saturating_sub(usable.saturating_sub(4));
    }
    Some(Some(chunks))
}

const SERIAL_SIZES: [usize; 12] = [0, 1, 2, 3, 4, 6, 8, 8, 0, 0, 0, 0];

struct Column {
    kind: u64,
    bytes: Vec<u8>,
}

fn columns(record: &[u8]) -> Option<Vec<Column>> {
    let (header_size, first) = varint(record, 0)?;
    let header_size = header_size as usize;
    let mut result = Vec::new();
    let mut body = header_size;
    let mut at = first;
    while at < header_size {
        let (kind, next) = varint(record, at)?;
        at = next;
        let size = if kind >= 12 {
            ((kind - 12) / 2) as usize
        } else {
            SERIAL_SIZES.get(kind as usize).copied().unwrap_or(0)
        };
        let start = body.min(record.len());
        let end = body.saturating_add(size).min(record.len());
        result.push(Column {
            kind,
            bytes: record[start..end].to_vec(),
        });
        body = body.saturating_add(size);
    }
    Some(result)
}

fn rows(database: &Database, root: usize) -> Option<Vec<Vec<u8>>> {
    let mut records = Vec::new();
    let mut pending = vec![root];
    let mut seen = std::collections::HashSet::new();
    while !pending.is_empty() && seen.len() < MAXIMUM_PAGES {
        let Some(number) = pending.pop() else {
            continue;
        };
        if !seen.insert(number) {
            continue;
        }
        let current = page(database, number);
        let header = if number == 1 { 100 } else { 0 };
        let kind = read_u8(current, header)?;
        if kind != 5 && kind != 13 {
            continue;
        }
        let cells = read_u16(current, header + 3)? as usize;
        let pointers = header + if kind == 5 { 12 } else { 8 };
        for index in 0..cells {
            let at = read_u16(current, pointers + index * 2)? as usize;
            if kind == 5 {
                pending.push(read_u32(current, at)? as usize);
            } else if let Some(Some(record)) = payload(database, current, at) {
                records.push(record);
            }
        }
        if kind == 5 {
            pending.push(read_u32(current, header + 8)? as usize);
        }
    }
    Some(records)
}

fn header_package(blob: &[u8]) -> Option<Option<RpmPackage>> {
    let count = read_u32(blob, 0)? as usize;
    let store = 8usize.checked_add(count.checked_mul(16)?)?;
    if store > blob.len() {
        return Some(None);
    }
    let mut values = std::collections::HashMap::new();
    let mut entry = 8usize;
    while entry < store {
        let tag = read_u32(blob, entry)?;
        if matches!(
            tag,
            TAG_NAME | TAG_VERSION | TAG_RELEASE | TAG_ARCH | TAG_MODULARITY_LABEL
        ) {
            let start = store.checked_add(read_u32(blob, entry + 8)? as usize)?;
            if start < blob.len() {
                let end = blob[start..]
                    .iter()
                    .position(|byte| *byte == 0)
                    .map(|i| start + i);
                if let Some(end) = end {
                    let value = String::from_utf8_lossy(&blob[start..end]).into_owned();
                    values.insert(tag, value);
                }
            }
        }
        entry += 16;
    }
    let name = values.get(&TAG_NAME).filter(|v| !v.is_empty());
    let version = values.get(&TAG_VERSION).filter(|v| !v.is_empty());
    let release = values.get(&TAG_RELEASE).filter(|v| !v.is_empty());
    let (Some(name), Some(version), Some(release)) = (name, version, release) else {
        return Some(None);
    };
    let arch = values.get(&TAG_ARCH).filter(|v| !v.is_empty()).cloned();
    let stream = values
        .get(&TAG_MODULARITY_LABEL)
        .and_then(|label| label.split(':').nth(1))
        .filter(|value| !value.is_empty())
        .map(str::to_owned);
    Some(Some(RpmPackage {
        name: name.clone(),
        version: format!("{version}-{release}"),
        arch,
        stream,
    }))
}

pub fn parse_rpm_database(data: &[u8]) -> Vec<RpmPackage> {
    parse_inner(data).unwrap_or_default()
}

fn parse_inner(data: &[u8]) -> Option<Vec<RpmPackage>> {
    if data.len() < 100 || data.get(0..16) != Some(b"SQLite format 3\0") {
        return Some(Vec::new());
    }
    let declared = read_u16(data, 16)?;
    let page_size = if declared == 1 {
        65_536usize
    } else {
        declared as usize
    };
    if page_size < 512 {
        return Some(Vec::new());
    }
    let usable = page_size.checked_sub(read_u8(data, 20)? as usize)?;
    let database = Database {
        data,
        page_size,
        usable,
    };
    let table_pages = rows(&database, 1)?;
    let mut root: Option<Vec<u8>> = None;
    for record in table_pages {
        let cols = columns(&record)?;
        let is_table = cols.first().map(|c| c.bytes.as_slice()) == Some(b"table");
        let is_packages = cols.get(1).map(|c| c.bytes.as_slice()) == Some(b"Packages");
        if is_table && is_packages {
            root = cols.get(3).map(|c| c.bytes.clone());
            break;
        }
    }
    let Some(root) = root.filter(|bytes| !bytes.is_empty()) else {
        return Some(Vec::new());
    };
    let mut pages_to_read = 0usize;
    for byte in &root {
        pages_to_read = pages_to_read
            .checked_mul(256)?
            .checked_add(*byte as usize)?;
    }
    let package_records = rows(&database, pages_to_read)?;
    let mut found = Vec::new();
    for record in package_records {
        let cols = columns(&record)?;
        let blob = cols
            .iter()
            .find(|column| column.kind >= 12 && column.kind % 2 == 0);
        if let Some(blob) = blob
            && let Some(Some(package)) = header_package(&blob.bytes)
        {
            found.push(package);
        }
    }
    Some(found)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_non_sqlite_and_damaged_input() {
        assert!(parse_rpm_database(b"").is_empty());
        let mut header = [0xffu8; 100];
        header[..16].copy_from_slice(b"SQLite format 3\0");
        assert!(parse_rpm_database(&header).is_empty());
        header[16..18].copy_from_slice(&512u16.to_be_bytes());
        let mut data = header.to_vec();
        data.extend(std::iter::repeat_n(0x0d, 1024));
        assert!(parse_rpm_database(&data).is_empty());
    }
}
