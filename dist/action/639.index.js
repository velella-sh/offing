export const id = 639;
export const ids = [639];
export const modules = {

/***/ 44639:
/***/ ((__webpack_module__, __webpack_exports__, __webpack_require__) => {

__webpack_require__.a(__webpack_module__, async (__webpack_handle_async_dependencies__, __webpack_async_result__) => { try {
/* harmony export */ __webpack_require__.d(__webpack_exports__, {
/* harmony export */   scanScripts: () => (/* binding */ scanScripts)
/* harmony export */ });
/* harmony import */ var node_fs_promises__WEBPACK_IMPORTED_MODULE_0__ = __webpack_require__(51455);
/* harmony import */ var semver__WEBPACK_IMPORTED_MODULE_1__ = __webpack_require__(62088);
/* harmony import */ var _source_usage_js__WEBPACK_IMPORTED_MODULE_2__ = __webpack_require__(12554);
/* harmony import */ var _source_files_js__WEBPACK_IMPORTED_MODULE_3__ = __webpack_require__(68418);
/* harmony import */ var _lockfiles_shared_js__WEBPACK_IMPORTED_MODULE_4__ = __webpack_require__(11149);
/* harmony import */ var _rules_js__WEBPACK_IMPORTED_MODULE_5__ = __webpack_require__(41492);
/* harmony import */ var _specifiers_js__WEBPACK_IMPORTED_MODULE_6__ = __webpack_require__(3826);
var __webpack_async_dependencies__ = __webpack_handle_async_dependencies__([_source_usage_js__WEBPACK_IMPORTED_MODULE_2__, _rules_js__WEBPACK_IMPORTED_MODULE_5__]);
([_source_usage_js__WEBPACK_IMPORTED_MODULE_2__, _rules_js__WEBPACK_IMPORTED_MODULE_5__] = __webpack_async_dependencies__.then ? (await __webpack_async_dependencies__)() : __webpack_async_dependencies__);







const SKIPPED = /(?:^|\/)(?:fixtures|__fixtures__|testdata|vendor)\//;
function specifierFinding({ rule, range }, specifier, file, excerpt) {
    const { line, column, text } = specifier;
    const usage = {
        kind: "import",
        language: file.language,
        symbol: text,
        location: { path: file.path, line, column },
        excerpt,
    };
    return {
        id: `${rule.id}:${file.path}:${line}`,
        ruleId: rule.id,
        title: rule.title,
        summary: `${rule.package} is imported as ${text}. ${rule.summary}`,
        severity: rule.severity,
        ...(semver__WEBPACK_IMPORTED_MODULE_1__.valid(range) ? {} : { confidence: "range" }),
        location: { path: file.path, line },
        ...(rule.replacement ? { replacement: rule.replacement } : {}),
        ...(rule.requires ? { requires: rule.requires } : {}),
        ...(rule.deadline ? { deadline: rule.deadline } : {}),
        ...(rule.migration ? { migration: rule.migration } : {}),
        sources: rule.sources,
        // shortcut: only the import line counts as usage; run the rule's matchers on `npm:` imports if call sites matter.
        usages: [usage],
        impact: (0,_source_usage_js__WEBPACK_IMPORTED_MODULE_2__.impactFor)([usage]),
    };
}
function findingsFor(specifier, rules, file, excerpt) {
    const range = specifier.range || "*";
    const project = {
        directory: file.path,
        manifestPath: file.absolutePath,
        contents: "",
        manifest: { dependencies: { [specifier.name]: range } },
        resolved: new Map(),
        graph: (0,_lockfiles_shared_js__WEBPACK_IMPORTED_MODULE_4__/* .emptyLockData */ .Xx)().graph,
    };
    return (0,_rules_js__WEBPACK_IMPORTED_MODULE_5__.matchPackageRules)(project, rules).map((match) => specifierFinding(match, specifier, file, excerpt));
}
/** The `npm:` and `jsr:` dependencies Deno and Bun scripts import without a manifest. */
async function scanScripts(root) {
    const findings = [];
    const unclassified = [];
    let rules;
    const files = (0,_source_files_js__WEBPACK_IMPORTED_MODULE_3__/* .sourceFileEntries */ .eP)(root, {
        include: (language) => language === "javascript" || language === "typescript",
    });
    for await (const file of files) {
        if (SKIPPED.test(file.path))
            continue;
        const source = await (0,node_fs_promises__WEBPACK_IMPORTED_MODULE_0__.readFile)(file.absolutePath, "utf8").catch(() => "");
        if (!/["'`](?:npm|jsr):/.test(source))
            continue;
        const lines = source.split("\n");
        const { literal, computed } = (0,_specifiers_js__WEBPACK_IMPORTED_MODULE_6__/* .importSpecifiers */ .b)(source, file.language);
        const unknown = (component, reference, line, reason) => unclassified.push({ component, reference, reason, location: { path: file.path, line } });
        for (const { text, line } of computed)
            unknown("import", text, line, "the specifier is computed at run time");
        for (const specifier of literal) {
            if (specifier.registry === "jsr") {
                unknown("jsr", specifier.text, specifier.line, "Offing has no lifecycle data for JSR packages");
                continue;
            }
            rules ??= await (0,_rules_js__WEBPACK_IMPORTED_MODULE_5__.loadPackageRules)();
            findings.push(...findingsFor(specifier, rules, file, (lines[specifier.line - 1] ?? "").trim()));
        }
    }
    return { findings, unclassified };
}
//# sourceMappingURL=scripts.js.map
__webpack_async_result__();
} catch(e) { __webpack_async_result__(e); } });

/***/ })

};
