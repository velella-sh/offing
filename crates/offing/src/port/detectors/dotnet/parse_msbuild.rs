//! Port of `src/detectors/dotnet/parse-msbuild.ts`.

use super::msbuild_xml::{XmlElement, js_trim, read_xml};
use serde::Serialize;

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct TargetDeclaration {
    pub value: String,
    pub line: u64,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct PackageDeclaration {
    pub kind: String,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
    pub line: u64,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MsbuildDeclarations {
    pub targets: Vec<TargetDeclaration>,
    pub packages: Vec<PackageDeclaration>,
    pub central_package_management: bool,
}

fn named(element: &XmlElement, name: &str) -> bool {
    element.name.to_lowercase() == name
}

fn target_declarations(element: &XmlElement) -> Vec<TargetDeclaration> {
    element
        .text
        .split(';')
        .map(js_trim)
        .filter(|part| !part.is_empty())
        .map(|value| TargetDeclaration {
            value: value.to_owned(),
            line: element.line,
        })
        .collect()
}

fn package_declaration(element: &XmlElement, kind: &str) -> Option<PackageDeclaration> {
    let name = element
        .attributes
        .get("include")
        .map(|attribute| js_trim(&attribute.value))
        .filter(|name| !name.is_empty())?
        .to_owned();
    let attribute = element.attributes.get("version");
    let child = element.children.iter().find(|candidate| {
        named(candidate, "version") && !candidate.attributes.contains_key("condition")
    });
    let attribute_value = attribute.map(|attribute| js_trim(&attribute.value));
    let version = attribute_value
        .filter(|value| !value.is_empty())
        .map(str::to_owned)
        .or_else(|| {
            child
                .map(|child| child.text.clone())
                .filter(|text| !text.is_empty())
        });
    let Some(version) = version else {
        return Some(PackageDeclaration {
            kind: kind.to_owned(),
            name,
            version: None,
            line: element.line,
        });
    };
    let line = if attribute_value.is_some_and(|value| !value.is_empty()) {
        attribute
            .map(|attribute| attribute.line)
            .unwrap_or(element.line)
    } else {
        child.map(|child| child.line).unwrap_or(element.line)
    };
    Some(PackageDeclaration {
        kind: kind.to_owned(),
        name,
        version: Some(version),
        line,
    })
}

fn apply_property(declarations: &mut MsbuildDeclarations, element: &XmlElement) {
    if named(element, "targetframework") || named(element, "targetframeworks") {
        declarations.targets.extend(target_declarations(element));
    } else if named(element, "managepackageversionscentrally")
        && element.text.to_lowercase() == "true"
    {
        declarations.central_package_management = true;
    }
}

fn apply_item(declarations: &mut MsbuildDeclarations, element: &XmlElement) {
    let reference = named(element, "packagereference");
    if !reference && !named(element, "packageversion") {
        return;
    }
    let kind = if reference { "reference" } else { "version" };
    if let Some(declaration) = package_declaration(element, kind) {
        declarations.packages.push(declaration);
    }
}

fn visit(
    element: &XmlElement,
    parent_name: Option<&str>,
    parent_conditioned: bool,
    declarations: &mut MsbuildDeclarations,
) {
    let conditioned = parent_conditioned || element.attributes.contains_key("condition");
    if let Some(parent) = parent_name
        && !conditioned
    {
        if parent.eq_ignore_ascii_case("propertygroup") {
            apply_property(declarations, element);
        } else if parent.eq_ignore_ascii_case("itemgroup") {
            apply_item(declarations, element);
        }
    }
    for child in &element.children {
        visit(child, Some(&element.name), conditioned, declarations);
    }
}

pub fn parse_msbuild(contents: &str) -> MsbuildDeclarations {
    let Some(root) = read_xml(contents) else {
        return MsbuildDeclarations::default();
    };
    if !named(&root, "project") {
        return MsbuildDeclarations::default();
    }
    let mut declarations = MsbuildDeclarations::default();
    visit(&root, None, false, &mut declarations);
    declarations
}
