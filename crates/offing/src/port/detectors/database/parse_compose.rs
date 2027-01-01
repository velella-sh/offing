//! Port of `src/detectors/database/parse-compose.ts`.

use serde::{Deserialize, Serialize};

use crate::port::detectors::container::parse_compose::{MAXIMUM_INPUT_BYTES, parse_compose};
use crate::port::detectors::container::parse_image::parse_image_reference;
use crate::port::required::CoreResult;

pub use crate::port::detectors::container::parse_compose::MAXIMUM_INPUT_BYTES as MAXIMUM_COMPOSE_BYTES;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DatabaseImageDeclaration {
    pub product: String,
    pub value: String,
    pub line: usize,
}

/// Parse database image tags from a Compose file without file, network, or process I/O.
pub fn parse_database_compose(contents: &str) -> CoreResult<Vec<DatabaseImageDeclaration>> {
    let _ = MAXIMUM_INPUT_BYTES;
    let mut declarations = Vec::new();
    for declaration in parse_compose(contents)? {
        if declaration.kind != "image" {
            continue;
        }
        let Some(reference) = parse_image_reference(&declaration.value)? else {
            continue;
        };
        let registry = reference
            .get("registry")
            .and_then(|value| value.as_str())
            .unwrap_or("");
        let Some(tag) = reference.get("tag").and_then(|value| value.as_str()) else {
            continue;
        };
        let repository = reference
            .get("repository")
            .and_then(|value| value.as_str())
            .unwrap_or("");
        if registry != "docker.io" || !repository.starts_with("library/") {
            continue;
        }
        let product = &repository["library/".len()..];
        if !matches!(
            product,
            "postgres" | "mysql" | "mariadb" | "redis" | "mongo"
        ) {
            continue;
        }
        declarations.push(DatabaseImageDeclaration {
            product: product.to_owned(),
            value: tag.to_owned(),
            line: declaration.line,
        });
    }
    Ok(declarations)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_only_official_database_images_with_a_tag() {
        let contents = "services:\n  a:\n    image: postgres:12\n  b:\n    image: ghcr.io/acme/postgres:12\n  c:\n    image: postgres\n";
        assert_eq!(
            parse_database_compose(contents).unwrap(),
            vec![DatabaseImageDeclaration {
                product: "postgres".to_owned(),
                value: "12".to_owned(),
                line: 3,
            }]
        );
    }
}
