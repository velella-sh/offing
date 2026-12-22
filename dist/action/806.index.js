export const id = 806;
export const ids = [806];
export const modules = {

/***/ 63806:
/***/ ((__unused_webpack___webpack_module__, __webpack_exports__, __webpack_require__) => {

__webpack_require__.r(__webpack_exports__);
/* harmony export */ __webpack_require__.d(__webpack_exports__, {
/* harmony export */   analyzeCsharpGuard: () => (/* binding */ analyzeCsharpGuard)
/* harmony export */ });
/* harmony import */ var _guard_symbols_js__WEBPACK_IMPORTED_MODULE_0__ = __webpack_require__(20940);

function csharpImport(node) {
    const module = (0,_guard_symbols_js__WEBPACK_IMPORTED_MODULE_0__/* .dottedName */ ._)(node.namedChild(node.namedChildCount - 1));
    if (!module)
        return undefined;
    const global = node.children.some((child) => child?.type === "global");
    const isStatic = node.children.some((child) => child?.type === "static");
    const alias = (0,_guard_symbols_js__WEBPACK_IMPORTED_MODULE_0__/* .dottedName */ ._)(node.childForFieldName("name"));
    return {
        module: module.replace(/^global::/, ""),
        kind: alias ? "alias" : isStatic ? "static-wildcard" : "namespace",
        ...(alias ? { alias } : {}),
        ...(global ? { global } : {}),
    };
}
function csharpCall(node) {
    const field = node.type === "object_creation_expression" ? "type" : "function";
    const target = node.childForFieldName(field);
    if (target?.type === "member_access_expression") {
        const receiver = target.childForFieldName("expression");
        if (receiver?.type === "object_creation_expression") {
            const type = (0,_guard_symbols_js__WEBPACK_IMPORTED_MODULE_0__/* .dottedName */ ._)(receiver.childForFieldName("type"));
            const member = (0,_guard_symbols_js__WEBPACK_IMPORTED_MODULE_0__/* .dottedName */ ._)(target.childForFieldName("name"));
            return type && member ? `${type}.${member}` : undefined;
        }
    }
    return (0,_guard_symbols_js__WEBPACK_IMPORTED_MODULE_0__/* .dottedName */ ._)(target);
}
/** Reads C# using directives, member calls and constructions from one snippet. */
function analyzeCsharpGuard(source) {
    return (0,_guard_symbols_js__WEBPACK_IMPORTED_MODULE_0__/* .analyzeGuardLanguage */ .W)("csharp", source, csharpImport, csharpCall);
}
//# sourceMappingURL=csharp.js.map

/***/ }),

/***/ 20940:
/***/ ((__unused_webpack___webpack_module__, __webpack_exports__, __webpack_require__) => {

/* harmony export */ __webpack_require__.d(__webpack_exports__, {
/* harmony export */   W: () => (/* binding */ analyzeGuardLanguage),
/* harmony export */   _: () => (/* binding */ dottedName)
/* harmony export */ });
/* harmony import */ var _tree_sitter_js__WEBPACK_IMPORTED_MODULE_0__ = __webpack_require__(60967);

const identifiers = new Set(["identifier", "field_identifier", "package_identifier", "type_identifier"]);
const dotted = new Set([
    "selector_expression",
    "scoped_identifier",
    "scoped_type_identifier",
    "field_access",
    "qualified_name",
    "member_access_expression",
]);
/** Reads an AST name without including comments, receivers that need type resolution, or type arguments. */
function dottedName(node, depth = 0) {
    if (!node || depth > 64)
        return undefined;
    if (identifiers.has(node.type))
        return node.text.replace(/^@/, "");
    if (node.type === "generic_type" || node.type === "generic_name")
        return dottedName(node.namedChild(0), depth + 1);
    if (node.type === "alias_qualified_name") {
        const part = dottedName(node.childForFieldName("name"), depth + 1);
        return part && node.childForFieldName("alias")?.text === "global" ? `global::${part}` : undefined;
    }
    if (!dotted.has(node.type))
        return undefined;
    const parts = node.namedChildren.filter((child) => child?.type !== "comment");
    const [left, right] = parts;
    const head = dottedName(left ?? null, depth + 1);
    const tail = dottedName(right ?? null, depth + 1);
    return head && tail ? `${head}.${tail}` : undefined;
}
function singleModule(imports, ...kinds) {
    const modules = new Set(imports.filter(({ kind }) => kinds.includes(kind)).map(({ module }) => module));
    return modules.size === 1 ? modules.values().next().value : undefined;
}
function sourceNames(imports) {
    const aliases = new Map();
    for (const { alias, module } of imports) {
        if (!alias)
            continue;
        const previous = aliases.get(alias);
        aliases.set(alias, previous === undefined || previous === module ? module : null);
    }
    return {
        aliases,
        namespace: singleModule(imports, "namespace"),
        staticModule: singleModule(imports, "static-wildcard", "dot"),
    };
}
function candidates(language, names, name, kind) {
    if (name.startsWith("global::"))
        return [name.slice("global::".length)];
    const parts = name.split(".");
    const first = parts[0] ?? name;
    const alias = names.aliases.get(first);
    if (alias === null)
        return [];
    if (alias)
        return [alias + name.slice(first.length)];
    if (parts.length === 1 && kind === "call" && names.staticModule)
        return [`${names.staticModule}.${name}`];
    if (language === "go")
        return [];
    if (names.namespace && parts.length === (kind === "construct" ? 1 : 2))
        return [`${names.namespace}.${name}`];
    return parts.length > 1 ? [name] : [];
}
/** Parses one snippet and returns recognized declarations and invocations at their original locations. */
async function analyzeGuardLanguage(language, source, readImport, readCall) {
    const tree = await (0,_tree_sitter_js__WEBPACK_IMPORTED_MODULE_0__/* .parseSource */ .PJ)(language, source);
    if (!tree)
        return undefined;
    try {
        const query = await (0,_tree_sitter_js__WEBPACK_IMPORTED_MODULE_0__/* .loadQuery */ .rc)(language, language);
        const captures = query.captures(tree.rootNode);
        const locate = (0,_tree_sitter_js__WEBPACK_IMPORTED_MODULE_0__/* .lineLocator */ .hl)(source);
        const imports = captures.flatMap(({ name, node }) => {
            const entry = name === "import" && !node.hasError ? readImport(node) : undefined;
            return entry ? [{ ...entry, ...locate(node.startIndex) }] : [];
        });
        const names = sourceNames(imports);
        const invocations = [];
        for (const { name, node } of captures) {
            if ((name !== "call" && name !== "construct") || node.hasError)
                continue;
            const written = readCall(node);
            if (written) {
                invocations.push({
                    kind: name,
                    name: written,
                    candidates: candidates(language, names, written, name),
                    ...locate(node.startIndex),
                });
            }
        }
        return { imports, invocations };
    }
    finally {
        tree.delete();
    }
}
//# sourceMappingURL=guard-symbols.js.map

/***/ })

};
