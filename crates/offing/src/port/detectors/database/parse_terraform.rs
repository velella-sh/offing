//! Port of `src/detectors/database/parse-terraform.ts`.

use regex::Regex;
use serde::{Deserialize, Serialize};
use std::sync::LazyLock;

use crate::port::detectors::terraform::hcl::{
    HclSource, MAXIMUM_DECLARATIONS, MAXIMUM_LINE_LENGTH, direct_blocks, line_at, prepare_hcl,
    string_attributes,
};
use crate::port::required::js_trim;

pub use crate::port::detectors::terraform::hcl::MAXIMUM_INPUT_BYTES;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DatabaseEngineVersionDeclaration {
    pub resource: String,
    pub name: String,
    pub engine: String,
    pub product: String,
    pub value: String,
    pub line: usize,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DatabaseTerraformUnclassified {
    pub resource: String,
    pub name: String,
    pub attribute: String,
    pub value: String,
    pub line: usize,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DatabaseTerraformParseResult {
    pub declarations: Vec<DatabaseEngineVersionDeclaration>,
    pub unclassified: Vec<DatabaseTerraformUnclassified>,
}

impl DatabaseTerraformParseResult {
    pub fn empty() -> Self {
        Self {
            declarations: Vec::new(),
            unclassified: Vec::new(),
        }
    }
}

#[derive(Clone, Copy)]
enum ResourceSpec {
    Aws {
        version_attribute: &'static str,
        engines: &'static [&'static str],
    },
    Azure {
        engine: &'static str,
    },
    GoogleCloudSql,
}

fn resource_spec(resource: &str) -> Option<ResourceSpec> {
    let spec = match resource {
        "aws_db_instance" => ResourceSpec::Aws {
            version_attribute: "engine_version",
            engines: &["postgres", "mysql", "mariadb"],
        },
        "aws_rds_cluster" => ResourceSpec::Aws {
            version_attribute: "engine_version",
            engines: &["postgres", "mysql"],
        },
        "aws_elasticache_cluster" | "aws_elasticache_replication_group" => ResourceSpec::Aws {
            version_attribute: "engine_version",
            engines: &["redis"],
        },
        "azurerm_postgresql_server" | "azurerm_postgresql_flexible_server" => {
            ResourceSpec::Azure { engine: "postgres" }
        }
        "azurerm_mysql_server" | "azurerm_mysql_flexible_server" => {
            ResourceSpec::Azure { engine: "mysql" }
        }
        "azurerm_mariadb_server" => ResourceSpec::Azure { engine: "mariadb" },
        _ if resource.starts_with("google_sql_") => ResourceSpec::GoogleCloudSql,
        _ => return None,
    };
    Some(spec)
}

static LABELS: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"^\s*"([^"\n]+)"\s*"([^"\n]+)"\s*$"#).expect("resource labels regex")
});
static ATTRIBUTE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^([A-Za-z_][A-Za-z0-9_-]*)[^\S\n]*=").expect("raw attribute regex")
});
static GOOGLE_DATABASE_VERSION: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(POSTGRES|MYSQL)_(\d+(?:_\d+)*)$").expect("google database version regex")
});

#[derive(Clone, Debug)]
struct RawAttribute {
    name: String,
    value: String,
    line: usize,
}

fn at_line_start(masked: &str, index: usize, start: usize) -> bool {
    let bytes = masked.as_bytes();
    let mut position = index;
    while position > start {
        position -= 1;
        let character = bytes[position];
        if character == b'\n' || character == b'{' {
            return true;
        }
        if character != b' ' && character != b'\t' {
            return false;
        }
    }
    true
}

fn expression_end(masked: &str, start: usize, end: usize) -> usize {
    let bytes = masked.as_bytes();
    let mut depth = 0i64;
    let mut index = start;
    while index < end {
        let character = bytes[index];
        if matches!(character, b'{' | b'[' | b'(') {
            depth += 1;
        } else if matches!(character, b'}' | b']' | b')') {
            if depth == 0 {
                return index;
            }
            depth -= 1;
        } else if depth == 0 && character == b'\n' {
            return index;
        }
        index += 1;
    }
    index
}

fn utf16_prefix_end(text: &str, maximum_units: usize) -> usize {
    let mut units = 0usize;
    let mut end = 0usize;
    for character in text.chars() {
        let length = character.len_utf16();
        if units + length > maximum_units {
            break;
        }
        units += length;
        end += character.len_utf8();
    }
    end
}

fn raw_attributes(hcl: &HclSource, start: usize, end: usize) -> Vec<RawAttribute> {
    let mut attributes = Vec::new();
    let mut depth = 0i64;
    let mut index = start;
    let bytes = hcl.aligned_masked.as_bytes();
    while index < end {
        let character = bytes[index];
        if matches!(character, b'{' | b'[' | b'(') {
            depth += 1;
            index += 1;
            continue;
        }
        if matches!(character, b'}' | b']' | b')') {
            depth -= 1;
            index += 1;
            continue;
        }
        if depth == 0
            && (character.is_ascii_alphabetic() || character == b'_')
            && at_line_start(&hcl.aligned_masked, index, start)
        {
            let slice_end = utf16_prefix_end(&hcl.aligned_masked[index..], MAXIMUM_LINE_LENGTH);
            if let Some(captures) =
                ATTRIBUTE.captures(&hcl.aligned_masked[index..index + slice_end])
            {
                let matched_end = captures.get(0).map(|group| group.end()).unwrap_or(0);
                let open = index + matched_end;
                let mut position = open;
                while position < end
                    && hcl.aligned_masked[position..]
                        .chars()
                        .next()
                        .is_some_and(char::is_whitespace)
                {
                    position += hcl.aligned_masked[position..]
                        .chars()
                        .next()
                        .map(char::len_utf8)
                        .unwrap_or(1);
                }
                let close = expression_end(&hcl.aligned_masked, position, end);
                attributes.push(RawAttribute {
                    name: captures
                        .get(1)
                        .map(|group| group.as_str().to_owned())
                        .unwrap_or_default(),
                    value: js_trim(&hcl.source[position..close]).to_owned(),
                    line: line_at(&hcl.source, position),
                });
                index = close;
                continue;
            }
        }
        index += hcl.aligned_masked[index..]
            .chars()
            .next()
            .map(char::len_utf8)
            .unwrap_or(1);
    }
    attributes
}

fn plain_literal(value: &str) -> Option<&str> {
    if !value.starts_with('"') || !value.ends_with('"') || value.len() < 2 {
        return None;
    }
    let inner = &value[1..value.len() - 1];
    if inner.is_empty()
        || inner.contains('\\')
        || inner.contains("${")
        || inner.contains("%{")
        || inner != js_trim(inner)
        || inner.contains('"')
        || inner.contains('\n')
    {
        return None;
    }
    Some(inner)
}

fn is_unclassifiable(raw: &RawAttribute) -> bool {
    !raw.value.is_empty() && raw.value != "\"\"" && plain_literal(&raw.value).is_none()
}

fn product_for(platform: &str, engine: &str) -> Option<&'static str> {
    match platform {
        "aws" => Some(match engine {
            "postgres" => "postgres",
            "mysql" => "mysql",
            "mariadb" => "mariadb",
            "redis" => "redis",
            _ => return None,
        }),
        "azure" => Some(match engine {
            "postgres" => "azure-database-postgresql",
            "mysql" => "azure-database-mysql",
            "mariadb" => "azure-database-mariadb",
            _ => return None,
        }),
        _ => Some(match engine {
            "postgres" => "google-cloud-sql-postgresql",
            "mysql" => "google-cloud-sql-mysql",
            _ => return None,
        }),
    }
}

fn google_engine_and_version(value: &str) -> Option<(&'static str, String)> {
    let captures = GOOGLE_DATABASE_VERSION.captures(value)?;
    let engine = match captures.get(1)?.as_str() {
        "POSTGRES" => "postgres",
        _ => "mysql",
    };
    let version = captures.get(2)?.as_str().replace('_', ".");
    Some((engine, version))
}

struct BlockContext {
    resource: String,
    name: String,
    literals: Vec<crate::port::detectors::terraform::hcl::StringAttribute>,
    raws: Vec<RawAttribute>,
}

fn unclassified(
    context: &BlockContext,
    attribute: &str,
    raw: &RawAttribute,
) -> DatabaseTerraformUnclassified {
    DatabaseTerraformUnclassified {
        resource: context.resource.clone(),
        name: context.name.clone(),
        attribute: attribute.to_owned(),
        value: raw.value.clone(),
        line: raw.line,
    }
}

fn parse_aws_block(
    context: &BlockContext,
    version_attribute: &str,
    engines: &[&str],
    declarations: &mut Vec<DatabaseEngineVersionDeclaration>,
    unreadable: &mut Vec<DatabaseTerraformUnclassified>,
) {
    let engine = context.literals.iter().find(|item| item.name == "engine");
    let version = context
        .literals
        .iter()
        .find(|item| item.name == version_attribute);
    if let Some(engine) = engine
        && !engines.contains(&engine.value.as_str())
    {
        return;
    }
    let declared_engine = context.raws.iter().find(|item| item.name == "engine");
    let declared_version = context
        .raws
        .iter()
        .find(|item| item.name == version_attribute);
    if engine.is_none()
        && let Some(raw) = declared_engine
        && is_unclassifiable(raw)
    {
        unreadable.push(unclassified(context, "engine", raw));
    }
    if version.is_none()
        && let Some(raw) = declared_version
        && is_unclassifiable(raw)
    {
        unreadable.push(unclassified(context, version_attribute, raw));
    }
    let (Some(engine), Some(version)) = (engine, version) else {
        return;
    };
    let Some(product) = product_for("aws", &engine.value) else {
        return;
    };
    declarations.push(DatabaseEngineVersionDeclaration {
        resource: context.resource.clone(),
        name: context.name.clone(),
        engine: engine.value.clone(),
        product: product.to_owned(),
        value: version.value.clone(),
        line: version.line,
    });
}

fn parse_azure_block(
    context: &BlockContext,
    engine: &str,
    declarations: &mut Vec<DatabaseEngineVersionDeclaration>,
    unreadable: &mut Vec<DatabaseTerraformUnclassified>,
) {
    let version = context.literals.iter().find(|item| item.name == "version");
    let Some(version) = version else {
        if let Some(declared) = context.raws.iter().find(|item| item.name == "version")
            && is_unclassifiable(declared)
        {
            unreadable.push(unclassified(context, "version", declared));
        }
        return;
    };
    let Some(product) = product_for("azure", engine) else {
        return;
    };
    declarations.push(DatabaseEngineVersionDeclaration {
        resource: context.resource.clone(),
        name: context.name.clone(),
        engine: engine.to_owned(),
        product: product.to_owned(),
        value: version.value.clone(),
        line: version.line,
    });
}

fn parse_google_block(
    context: &BlockContext,
    declarations: &mut Vec<DatabaseEngineVersionDeclaration>,
    unreadable: &mut Vec<DatabaseTerraformUnclassified>,
) {
    let version = context
        .literals
        .iter()
        .find(|item| item.name == "database_version");
    let Some(version) = version else {
        if let Some(declared) = context
            .raws
            .iter()
            .find(|item| item.name == "database_version")
            && is_unclassifiable(declared)
        {
            unreadable.push(unclassified(context, "database_version", declared));
        }
        return;
    };
    let Some((engine, value)) = google_engine_and_version(&version.value) else {
        return;
    };
    let Some(product) = product_for("google-cloud-sql", engine) else {
        return;
    };
    declarations.push(DatabaseEngineVersionDeclaration {
        resource: context.resource.clone(),
        name: context.name.clone(),
        engine: engine.to_owned(),
        product: product.to_owned(),
        value,
        line: version.line,
    });
}

/// Parse managed database versions and unreadable version expressions from a `*.tf` file.
pub fn parse_database_terraform(contents: &str) -> DatabaseTerraformParseResult {
    let Some(hcl) = prepare_hcl(contents) else {
        return DatabaseTerraformParseResult::empty();
    };
    let mut declarations = Vec::new();
    let mut unreadable = Vec::new();
    for block in direct_blocks(&hcl, 0, hcl.aligned_masked.len()) {
        if block.name != "resource" {
            continue;
        }
        let Some(captures) = LABELS.captures(&block.header) else {
            continue;
        };
        let Some(resource) = captures.get(1).map(|group| group.as_str().to_owned()) else {
            continue;
        };
        let Some(name) = captures.get(2).map(|group| group.as_str().to_owned()) else {
            continue;
        };
        let Some(spec) = resource_spec(&resource) else {
            continue;
        };
        let context = BlockContext {
            resource,
            name,
            literals: string_attributes(&hcl, block.body_start, block.body_end),
            raws: raw_attributes(&hcl, block.body_start, block.body_end),
        };
        match spec {
            ResourceSpec::Aws {
                version_attribute,
                engines,
            } => parse_aws_block(
                &context,
                version_attribute,
                engines,
                &mut declarations,
                &mut unreadable,
            ),
            ResourceSpec::Azure { engine, .. } => {
                parse_azure_block(&context, engine, &mut declarations, &mut unreadable)
            }
            ResourceSpec::GoogleCloudSql => {
                parse_google_block(&context, &mut declarations, &mut unreadable)
            }
        }
        if declarations.len() >= MAXIMUM_DECLARATIONS || unreadable.len() >= MAXIMUM_DECLARATIONS {
            declarations.truncate(MAXIMUM_DECLARATIONS);
            unreadable.truncate(MAXIMUM_DECLARATIONS);
            return DatabaseTerraformParseResult {
                declarations,
                unclassified: unreadable,
            };
        }
    }
    DatabaseTerraformParseResult {
        declarations,
        unclassified: unreadable,
    }
}
