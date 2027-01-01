//! Port of `src/fleet/archive.ts`.

use std::fs::{self, OpenOptions};
use std::io::Read;
use std::path::Path;

use flate2::read::MultiGzDecoder;

use crate::port::fleet::git::is_safe_tree_path;
use crate::port::fleet::host::FleetSelection;
use crate::port::required::{CoreResult, JsError};

pub const MAX_COMPRESSED_BYTES: usize = 32 * 1024 * 1024;
pub const DOWNLOAD_LIMIT_MESSAGE: &str = "Fleet archive exceeds the 32 MiB download limit.";
const MAX_ARCHIVE_BYTES: usize = 128 * 1024 * 1024;
const BLOCK: usize = 512;

fn host_error(message: &str) -> JsError {
    JsError::new("FleetHostError", message)
}

/// ```typescript
/// archiveBytes(response: Response): Promise<Buffer>
/// ```
pub fn archive_bytes(body: Option<&[u8]>) -> CoreResult<Vec<u8>> {
    let Some(body) = body else {
        return Err(host_error("Fleet archive has no body."));
    };
    if body.len() > MAX_COMPRESSED_BYTES {
        return Err(host_error(DOWNLOAD_LIMIT_MESSAGE));
    }
    Ok(body.to_vec())
}

fn field(header: &[u8], offset: usize, length: usize) -> String {
    if offset >= header.len() {
        return String::new();
    }
    let end = offset.saturating_add(length).min(header.len());
    let slice = &header[offset..end];
    let stop = slice
        .iter()
        .position(|byte| *byte == 0)
        .unwrap_or(slice.len());
    String::from_utf8_lossy(&slice[..stop]).into_owned()
}

/// ```typescript
/// paxPath(body: Buffer): string | undefined
/// ```
pub fn pax_path(body: &[u8]) -> Option<String> {
    let mut offset = 0usize;
    while offset < body.len() {
        let Some(space_relative) = body[offset..].iter().position(|byte| *byte == b' ') else {
            break;
        };
        let space = offset + space_relative;
        let length_text = String::from_utf8_lossy(&body[offset..space]);
        let Ok(length) = length_text.trim().parse::<f64>() else {
            break;
        };
        if !length.is_finite() || length.fract() != 0.0 || length.abs() > 9_007_199_254_740_991.0 {
            break;
        }
        let length = length as usize;
        if length <= space - offset + 1 || offset + length > body.len() {
            break;
        }
        let item = String::from_utf8_lossy(&body[space + 1..offset + length - 1]).into_owned();
        if let Some(path) = item.strip_prefix("path=") {
            return Some(path.to_owned());
        }
        offset += length;
    }
    None
}

/// ```typescript
/// writeInputs(tar: Buffer, directory: string, selection: FleetSelection): Promise<void>
/// ```
pub fn write_inputs(tar: &[u8], directory: &str, selection: &FleetSelection) -> CoreResult<()> {
    let mut override_path: Option<String> = None;
    let mut offset = 0usize;
    while offset + BLOCK <= tar.len() {
        let header = &tar[offset..offset + BLOCK];
        let name = field(header, 0, 100);
        if name.is_empty() {
            return Ok(());
        }
        let size_field = field(header, 124, 12).trim().to_owned();
        let bytes = if !size_field.is_empty()
            && size_field
                .chars()
                .all(|character| ('0'..='7').contains(&character))
        {
            usize::from_str_radix(&size_field, 8).ok()
        } else {
            None
        };
        let Some(bytes) = bytes else {
            return Err(host_error("Fleet archive contains a malformed entry."));
        };
        if offset + BLOCK + bytes > tar.len() {
            return Err(host_error("Fleet archive contains a malformed entry."));
        }
        let body = &tar[offset + BLOCK..offset + BLOCK + bytes];
        offset += BLOCK + bytes.div_ceil(BLOCK) * BLOCK;
        let entry_type = field(header, 156, 1);
        if entry_type == "x" || entry_type == "L" {
            override_path = if entry_type == "x" {
                pax_path(body)
            } else {
                Some(field(body, 0, body.len()))
            };
            continue;
        }
        let prefix = field(header, 345, 155);
        let archive_path = override_path.take().unwrap_or_else(|| {
            if prefix.is_empty() {
                name
            } else {
                format!("{prefix}/{name}")
            }
        });
        let slash = archive_path.find('/');
        if (!entry_type.is_empty() && entry_type != "0")
            || slash.is_none_or(|index| index == 0)
            || !is_safe_tree_path(&archive_path)
        {
            continue;
        }
        let path = &archive_path[slash.unwrap() + 1..];
        if !selection.includes(path) {
            continue;
        }
        let destination = Path::new(directory).join(path);
        if let Some(parent) = destination.parent() {
            fs::create_dir_all(parent).map_err(|error| JsError::error(error.to_string()))?;
        }
        let mut options = OpenOptions::new();
        options.write(true).create_new(true);
        let mut file = options
            .open(&destination)
            .map_err(|error| JsError::error(error.to_string()))?;
        use std::io::Write;
        file.write_all(body)
            .map_err(|error| JsError::error(error.to_string()))?;
    }
    Err(host_error("Fleet archive is missing its end marker."))
}

fn decompress(compressed: &[u8]) -> CoreResult<Vec<u8>> {
    let mut decoder = MultiGzDecoder::new(compressed);
    let mut output = Vec::new();
    let mut chunk = [0u8; 16 * 1024];
    loop {
        match decoder.read(&mut chunk) {
            Ok(0) => return Ok(output),
            Ok(count) => {
                if output.len() + count > MAX_ARCHIVE_BYTES {
                    return Err(host_error(
                        "Fleet archive is invalid or exceeds the 128 MiB decompression limit.",
                    ));
                }
                output.extend_from_slice(&chunk[..count]);
            }
            Err(_) => {
                return Err(host_error(
                    "Fleet archive is invalid or exceeds the 128 MiB decompression limit.",
                ));
            }
        }
    }
}

/// ```typescript
/// fetchArchiveTree(response: Response, directory: string, selection: FleetSelection): Promise<number>
/// ```
pub fn fetch_archive_tree(
    body: Option<&[u8]>,
    directory: &str,
    selection: &FleetSelection,
) -> CoreResult<f64> {
    let compressed = archive_bytes(body)?;
    let tar = decompress(&compressed)?;
    write_inputs(&tar, directory, selection)?;
    Ok(compressed.len() as f64)
}
