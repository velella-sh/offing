export const id = 579;
export const ids = [579];
export const modules = {

/***/ 27579:
/***/ ((__webpack_module__, __webpack_exports__, __webpack_require__) => {

__webpack_require__.a(__webpack_module__, async (__webpack_handle_async_dependencies__, __webpack_async_result__) => { try {
__webpack_require__.r(__webpack_exports__);
/* harmony export */ __webpack_require__.d(__webpack_exports__, {
/* harmony export */   chainEvidence: () => (/* binding */ chainEvidence),
/* harmony export */   renderLineageMermaid: () => (/* binding */ renderLineageMermaid),
/* harmony export */   renderLineageText: () => (/* binding */ renderLineageText)
/* harmony export */ });
/* harmony import */ var _mermaid_js__WEBPACK_IMPORTED_MODULE_0__ = __webpack_require__(13494);
var __webpack_async_dependencies__ = __webpack_handle_async_dependencies__([_mermaid_js__WEBPACK_IMPORTED_MODULE_0__]);
_mermaid_js__WEBPACK_IMPORTED_MODULE_0__ = (__webpack_async_dependencies__.then ? (await __webpack_async_dependencies__)() : __webpack_async_dependencies__)[0];

function inline(value) {
    return value.replace(/[\p{Cc}\u202a-\u202e\u2066-\u2069]/gu, " ");
}
function location(link) {
    return `${link.repository ? `${inline(link.repository)}/` : ""}${inline(link.path)}:${link.line}`;
}
function linkLabel(link) {
    const reference = inline(link.reference);
    const resolved = link.resolvedReference ? ` → ${inline(link.resolvedReference)}` : "";
    return `${link.relationship.toUpperCase()} ${reference}${resolved} (${location(link)})`;
}
function details(link) {
    const status = [link.status, link.deadline, link.reason].filter(Boolean).join(", ");
    const tags = link.matchingTags?.length ? `; matching tags: ${link.matchingTags.join(", ")}` : "";
    const producer = link.producer ? `; build: ${location(link.producer)}` : "";
    const os = typeof link.baseOs === "object"
        ? `; base OS: ${inline(link.baseOs.family)} ${inline(link.baseOs.version)}${link.baseOs.codename ? ` (${inline(link.baseOs.codename)})` : ""}`
        : link.baseOs === "no-data"
            ? "; base OS: no-data"
            : "";
    const incomplete = link.tagLookupIncomplete ? "; tag listing incomplete" : "";
    return `[${status}${os}${tags}${incomplete}${producer}]`;
}
/** The full evidence leading to one actionable link, including every route to a shared stage. */
function chainEvidence(chain, target) {
    const edges = new Set();
    const visited = new Set();
    function visit(index) {
        if (visited.has(index))
            return;
        visited.add(index);
        const link = chain.links[index];
        if (!link)
            return;
        if (link.parents.length === 0)
            edges.add(`${inline(chain.image)} → ${linkLabel(link)}`);
        if (link.producer)
            edges.add(`${inline(link.reference)} build declaration at ${location(link.producer)}`);
        for (const parent of link.parents) {
            visit(parent);
            const previous = chain.links[parent];
            if (previous)
                edges.add(`${linkLabel(previous)} → ${linkLabel(link)}`);
        }
    }
    visit(target);
    return `Image lineage: ${[...edges].join("; ")}.`;
}
function childrenOf(chain) {
    const edges = new Map();
    for (const [index, link] of chain.links.entries()) {
        for (const parent of link.parents) {
            const targets = edges.get(parent);
            if (targets)
                targets.push(index);
            else
                edges.set(parent, [index]);
        }
    }
    return edges;
}
function renderChain(chain) {
    const lines = [`${inline(chain.image)} (${location(chain)})`];
    const children = childrenOf(chain);
    const visited = new Set();
    function tree(index, indentation) {
        const link = chain.links[index];
        if (!link)
            return;
        if (visited.has(index)) {
            lines.push(`${indentation}↳ ${linkLabel(link)} (shared stage)`);
            return;
        }
        visited.add(index);
        lines.push(`${indentation}└─ ${linkLabel(link)} ${details(link)}`);
        for (const child of children.get(index) ?? [])
            tree(child, `${indentation}   `);
    }
    tree(0, "  ");
    if (chain.truncated)
        lines.push("  … lineage incomplete (cycle or link limit)");
    return lines;
}
function renderLineageText(result) {
    return result.chains.map((chain) => renderChain(chain).join("\n")).join("\n\n") || "No image declarations found.";
}
function renderLineageMermaid(result) {
    const lines = ["flowchart TD"];
    for (const [chainIndex, chain] of result.chains.entries()) {
        const root = `chain${chainIndex}`;
        lines.push(`  ${root}["${(0,_mermaid_js__WEBPACK_IMPORTED_MODULE_0__/* .escapeMermaidLabel */ .x2)(`${inline(chain.image)} (${location(chain)})`)}"]`);
        for (const [index, link] of chain.links.entries()) {
            const node = `${root}_${index}`;
            const label = (0,_mermaid_js__WEBPACK_IMPORTED_MODULE_0__/* .escapeMermaidLabel */ .x2)(`${linkLabel(link)} ${details(link)}`);
            lines.push(`  ${node}["${label}"]`);
            for (const parent of link.parents.length > 0 ? link.parents : [-1]) {
                lines.push(`  ${parent === -1 ? root : `${root}_${parent}`} --> ${node}`);
            }
        }
        if (chain.truncated)
            lines.push(`  ${root} --> ${root}_partial["Lineage incomplete"]`);
    }
    return lines.join("\n");
}
//# sourceMappingURL=render.js.map
__webpack_async_result__();
} catch(e) { __webpack_async_result__(e); } });

/***/ })

};
