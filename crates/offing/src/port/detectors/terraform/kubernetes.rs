//! Port of `src/detectors/terraform/kubernetes.ts`.

use regex::Regex;
use serde::{Deserialize, Serialize};
use std::sync::LazyLock;

use crate::port::detectors::terraform::hcl::{
    HclAttributeValue, HclBlock, MAXIMUM_DECLARATIONS, attribute_values, direct_blocks, prepare_hcl,
};

pub type ManagedKubernetesProduct = &'static str;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ManagedKubernetesDeclaration {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product: Option<String>,
    pub block: String,
    pub name: String,
    pub attribute: String,
    pub value: String,
    pub literal: bool,
    pub line: usize,
}

fn module_address(source: &str) -> String {
    let without_query = source.split('?').next().unwrap_or("");
    let without_submodule = without_query.split("//").next().unwrap_or("");
    let lower = without_submodule.to_lowercase();
    let without_host = lower
        .strip_prefix("registry.terraform.io/")
        .unwrap_or(&lower);
    without_host.to_owned()
}

struct ModuleSpec {
    product: ManagedKubernetesProduct,
    attributes: &'static [&'static str],
}

fn module_spec(address: &str) -> Option<ModuleSpec> {
    match address {
        "terraform-aws-modules/eks/aws" => Some(ModuleSpec {
            product: "amazon-eks",
            attributes: &["cluster_version", "kubernetes_version"],
        }),
        "azure/aks/azurerm" => Some(ModuleSpec {
            product: "azure-kubernetes-service",
            attributes: &["kubernetes_version"],
        }),
        "terraform-google-modules/kubernetes-engine/google" => Some(ModuleSpec {
            product: "google-kubernetes-engine",
            attributes: &["kubernetes_version", "min_master_version"],
        }),
        _ => None,
    }
}

const VERSION_ATTRIBUTES: [&str; 3] = [
    "cluster_version",
    "kubernetes_version",
    "min_master_version",
];

fn block_identity(block: &HclBlock) -> Option<(String, String)> {
    if block.name == "resource" {
        static LABELS: LazyLock<Regex> = LazyLock::new(|| {
            Regex::new(r#"^\s*"([^"\n]+)"\s*"([^"\n]+)"\s*$"#).expect("resource labels")
        });
        let captures = LABELS.captures(&block.header)?;
        return Some((
            captures.get(1)?.as_str().to_owned(),
            captures.get(2)?.as_str().to_owned(),
        ));
    }
    if block.name == "module" {
        static LABEL: LazyLock<Regex> =
            LazyLock::new(|| Regex::new(r#"^\s*"([^"\n]+)"\s*$"#).expect("module label"));
        let captures = LABEL.captures(&block.header)?;
        return Some(("module".to_owned(), captures.get(1)?.as_str().to_owned()));
    }
    None
}

fn to_declaration(
    block_type: &str,
    name: &str,
    attribute: &HclAttributeValue,
    product: Option<&str>,
) -> ManagedKubernetesDeclaration {
    ManagedKubernetesDeclaration {
        product: product.map(str::to_owned),
        block: block_type.to_owned(),
        name: name.to_owned(),
        attribute: attribute.name.clone(),
        value: attribute.value.clone(),
        literal: attribute.literal,
        line: attribute.line,
    }
}

fn module_declarations(
    name: &str,
    attributes: &[HclAttributeValue],
) -> Vec<ManagedKubernetesDeclaration> {
    let source = attributes
        .iter()
        .find(|attribute| attribute.name == "source");
    let address = source
        .filter(|attribute| attribute.literal)
        .map(|attribute| module_address(&attribute.value));
    let module = address.as_deref().and_then(module_spec);
    attributes
        .iter()
        .filter(|attribute| match &module {
            Some(module) => module.attributes.contains(&attribute.name.as_str()),
            None => VERSION_ATTRIBUTES.contains(&attribute.name.as_str()),
        })
        .map(|attribute| {
            to_declaration(
                "module",
                name,
                attribute,
                module.as_ref().map(|module| module.product),
            )
        })
        .collect()
}

fn resource_declarations(
    block_type: &str,
    name: &str,
    attributes: &[HclAttributeValue],
) -> Vec<ManagedKubernetesDeclaration> {
    let (attribute_name, product): (&str, ManagedKubernetesProduct) = match block_type {
        "google_container_cluster" => ("min_master_version", "google-kubernetes-engine"),
        "azurerm_kubernetes_cluster" => ("kubernetes_version", "azure-kubernetes-service"),
        _ => return Vec::new(),
    };
    attributes
        .iter()
        .filter(|attribute| attribute.name == attribute_name)
        .map(|attribute| to_declaration(block_type, name, attribute, Some(product)))
        .collect()
}

/// Parse managed Kubernetes control-plane versions from a `*.tf` file.
pub fn parse_managed_kubernetes(contents: &str) -> Vec<ManagedKubernetesDeclaration> {
    let Some(hcl) = prepare_hcl(contents) else {
        return Vec::new();
    };
    let mut declarations = Vec::new();
    for block in direct_blocks(&hcl, 0, hcl.masked.len()) {
        let Some((block_type, name)) = block_identity(&block) else {
            continue;
        };
        let attributes = attribute_values(&hcl, block.body_start, block.body_end);
        if block_type == "module" {
            declarations.extend(module_declarations(&name, &attributes));
        } else {
            declarations.extend(resource_declarations(&block_type, &name, &attributes));
        }
    }
    declarations.truncate(MAXIMUM_DECLARATIONS);
    declarations
}
