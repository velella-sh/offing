//! Port of `src/image-scan/input.ts`.

use std::sync::LazyLock;
use std::sync::atomic::{AtomicUsize, Ordering};

use regex::Regex;
use serde::{Deserialize, Serialize};

use crate::port::detectors::container::parse_image::parse_image_reference;
use crate::port::offing_error::{PortError, PortResult, js_resolve, node_fs_error};
use crate::port::paths::relative_posix;
use crate::port::required::js_trim;

use super::archive::{ArchiveContents, read_archive};

const REFERENCE: &str = "image:";

static IMAGE_REFERENCE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^[a-zA-Z0-9][a-zA-Z0-9._/:@-]*$").expect("image ref"));
static IMAGE_ID: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^sha256:[a-f0-9]{64}$").expect("image id"));

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ImageInput {
    pub target: String,
    #[serde(default)]
    pub pull: bool,
}

fn invalid_argument(message: impl Into<String>) -> PortError {
    PortError::offing("invalid-argument", message)
}

/// ```typescript
/// reference(input: ImageInput): string | undefined
/// ```
pub fn reference(input: &ImageInput) -> PortResult<Option<String>> {
    if !input.target.starts_with(REFERENCE) {
        if input.pull {
            return Err(invalid_argument(
                "Image pulling requires an image:<ref> target.",
            ));
        }
        return Ok(None);
    }
    let reference = &input.target[REFERENCE.len()..];
    let valid_reference = IMAGE_REFERENCE.is_match(reference)
        && parse_image_reference(reference).ok().flatten().is_some();
    if !valid_reference {
        return Err(invalid_argument(
            "Expected image:<ref> with a literal Docker image reference.",
        ));
    }
    Ok(Some(reference.to_owned()))
}

fn read_file(path: &str) -> PortResult<ArchiveContents> {
    let metadata = std::fs::metadata(path)
        .map_err(|error| PortError::plain(node_fs_error(&error, "stat", path).message))?;
    if !metadata.is_file() {
        return Err(PortError::plain("Expected a regular image archive."));
    }
    read_archive(path)
}

struct TempDirectory {
    path: std::path::PathBuf,
}

impl TempDirectory {
    fn new(label: &str) -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let id = NEXT.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!("offing-{label}-{}-{id}", std::process::id()));
        let _ = std::fs::remove_dir_all(&path);
        std::fs::create_dir_all(&path).expect("temp directory");
        Self { path }
    }
}

impl Drop for TempDirectory {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.path);
    }
}

fn docker(args: &[&str], cwd: &std::path::Path) -> Result<String, String> {
    let output = std::process::Command::new("docker")
        .args(args)
        .current_dir(cwd)
        .output()
        .map_err(|error| error.to_string())?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let stdout = String::from_utf8_lossy(&output.stdout);
        let detail = format!("{}{}", stderr, stdout);
        let trimmed = detail.trim();
        return Err(if trimmed.is_empty() {
            format!("docker {} failed", args.join(" "))
        } else {
            trimmed.to_owned()
        });
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

fn read_local_image(reference: &str, pull: bool) -> PortResult<ArchiveContents> {
    let cwd = TempDirectory::new("image");
    let result = (|| -> Result<ArchiveContents, String> {
        if pull {
            docker(&["image", "pull", "--quiet", "--", reference], &cwd.path)?;
        }
        let inspected = docker(
            &["image", "inspect", "--format", "{{.Id}}", "--", reference],
            &cwd.path,
        )?;
        let id = js_trim(&inspected).to_owned();
        if !IMAGE_ID.is_match(&id) {
            return Err("Docker did not return one image ID.".into());
        }
        let archive = cwd.path.join("image.tar");
        let archive_text = archive.to_string_lossy().into_owned();
        docker(
            &["image", "save", "--output", &archive_text, "--", &id],
            &cwd.path,
        )?;
        read_file(&archive_text).map_err(|error| error.message)
    })();
    result.map_err(PortError::plain)
}

fn archive_path(target: &str, root: &str, workspace_only: bool) -> PortResult<String> {
    let absolute = js_resolve(&[root, target]);
    let real = std::fs::canonicalize(&absolute)
        .map(|path| path.to_string_lossy().into_owned())
        .map_err(|error| PortError::plain(node_fs_error(&error, "realpath", &absolute).message))?;
    if workspace_only {
        let root_real = std::fs::canonicalize(root)
            .map(|path| path.to_string_lossy().into_owned())
            .map_err(|error| PortError::plain(node_fs_error(&error, "realpath", root).message))?;
        let relative =
            relative_posix(&root_real, &real).map_err(|error| PortError::plain(error.message))?;
        let outside = relative == ".."
            || relative.starts_with("../")
            || std::path::Path::new(&relative).is_absolute();
        if outside {
            return Err(PortError::plain(
                "The image archive must be inside the scan root.",
            ));
        }
    }
    Ok(real)
}

/// ```typescript
/// readImage(input: ImageInput, root: string, workspaceOnly: boolean): ReturnType<typeof readArchive>
/// ```
pub fn read_image(
    input: &ImageInput,
    root: &str,
    workspace_only: bool,
) -> PortResult<ArchiveContents> {
    let reference = reference(input)?;
    let result = match reference {
        None => archive_path(&input.target, root, workspace_only).and_then(|path| read_file(&path)),
        Some(reference) => read_local_image(&reference, input.pull),
    };
    match result {
        Ok(contents) => Ok(contents),
        Err(error) => {
            let message = js_trim(&error.message).to_owned();
            Err(PortError::offing(
                "invalid-input",
                format!(
                    "Cannot read image {}: {}",
                    serde_json::to_string(&input.target).unwrap_or_else(|_| "\"\"".into()),
                    message
                ),
            ))
        }
    }
}
