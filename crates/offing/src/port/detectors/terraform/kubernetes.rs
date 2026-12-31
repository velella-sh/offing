//! Scaffold for `src/detectors/terraform/kubernetes.ts`.

const SOURCE: &str = "src/detectors/terraform/kubernetes.ts";

/// ```typescript
/// moduleAddress(source: string): string
/// ```
pub fn module_address(_source_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "moduleAddress")
}

/// ```typescript
/// blockIdentity(block: HclBlock): { blockType: string; name: string } | undefined
/// ```
pub fn block_identity(
    _block_1: &serde_json::Value,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "blockIdentity")
}

/// ```typescript
/// toDeclaration(blockType: string, name: string, attribute: HclAttributeValue, product: ManagedKubernetesProduct | undefined): ManagedKubernetesDeclaration
/// ```
pub fn to_declaration(
    _block_type_1: &str,
    _name_2: &str,
    _attribute_3: &serde_json::Value,
    _product_4: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "toDeclaration")
}

/// ```typescript
/// moduleDeclarations(name: string, attributes: readonly HclAttributeValue[]): ManagedKubernetesDeclaration[]
/// ```
pub fn module_declarations(
    _name_1: &str,
    _attributes_2: &[serde_json::Value],
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "moduleDeclarations")
}

/// ```typescript
/// callback_127_34(attribute)
/// ```
pub fn module_declarations_callback_127_34(
    _attribute_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_127_34")
}

/// ```typescript
/// callback_131_13(attribute)
/// ```
pub fn module_declarations_callback_131_13(
    _attribute_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_131_13")
}

/// ```typescript
/// callback_134_10(attribute)
/// ```
pub fn module_declarations_callback_134_10(
    _attribute_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_134_10")
}

/// ```typescript
/// resourceDeclarations(blockType: string, name: string, attributes: readonly HclAttributeValue[]): ManagedKubernetesDeclaration[]
/// ```
pub fn resource_declarations(
    _block_type_1: &str,
    _name_2: &str,
    _attributes_3: &[serde_json::Value],
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "resourceDeclarations")
}

/// ```typescript
/// callback_145_29(attribute)
/// ```
pub fn resource_declarations_callback_145_29(
    _attribute_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_145_29")
}

/// ```typescript
/// parseManagedKubernetes(contents: string): ManagedKubernetesDeclaration[]
/// ```
pub fn parse_managed_kubernetes(_contents_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "parseManagedKubernetes")
}

/// ```typescript
/// callback_156_72(block)
/// ```
pub fn parse_managed_kubernetes_callback_156_72(
    _block_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_156_72")
}
