export const id = 171;
export const ids = [171];
export const modules = {

/***/ 32734:
/***/ ((__webpack_module__, __webpack_exports__, __webpack_require__) => {

__webpack_require__.a(__webpack_module__, async (__webpack_handle_async_dependencies__, __webpack_async_result__) => { try {
/* harmony export */ __webpack_require__.d(__webpack_exports__, {
/* harmony export */   K: () => (/* binding */ otherDevEngineFindings),
/* harmony export */   _: () => (/* binding */ devEngineEntries)
/* harmony export */ });
/* harmony import */ var _ebb_data_js__WEBPACK_IMPORTED_MODULE_0__ = __webpack_require__(99879);
/* harmony import */ var _velella_ebb_registry__WEBPACK_IMPORTED_MODULE_1__ = __webpack_require__(97770);
/* harmony import */ var _velella_ebb_purl__WEBPACK_IMPORTED_MODULE_2__ = __webpack_require__(63828);
/* harmony import */ var semver__WEBPACK_IMPORTED_MODULE_3__ = __webpack_require__(62088);
/* harmony import */ var _rule_finding_js__WEBPACK_IMPORTED_MODULE_6__ = __webpack_require__(58591);
/* harmony import */ var _version_files_mise_js__WEBPACK_IMPORTED_MODULE_4__ = __webpack_require__(80848);
/* harmony import */ var _json_lines_js__WEBPACK_IMPORTED_MODULE_5__ = __webpack_require__(1901);
var __webpack_async_dependencies__ = __webpack_handle_async_dependencies__([_ebb_data_js__WEBPACK_IMPORTED_MODULE_0__, _velella_ebb_registry__WEBPACK_IMPORTED_MODULE_1__]);
([_ebb_data_js__WEBPACK_IMPORTED_MODULE_0__, _velella_ebb_registry__WEBPACK_IMPORTED_MODULE_1__] = __webpack_async_dependencies__.then ? (await __webpack_async_dependencies__)() : __webpack_async_dependencies__);







function devEngineEntries(contents, section) {
    if (!contents.includes('"devEngines"') && !contents.includes("\\"))
        return [];
    const engines = (0,_json_lines_js__WEBPACK_IMPORTED_MODULE_5__/* .member */ .Dc)((0,_json_lines_js__WEBPACK_IMPORTED_MODULE_5__/* .readJsonLines */ .sS)(contents, { comments: false }), "devEngines")?.value;
    const field = (0,_json_lines_js__WEBPACK_IMPORTED_MODULE_5__/* .member */ .Dc)(engines, section)?.value;
    const entries = field?.kind === "array" ? field.items : [field];
    return entries.flatMap((entry) => {
        const name = (0,_json_lines_js__WEBPACK_IMPORTED_MODULE_5__/* .member */ .Dc)(entry, "name")?.value;
        const version = (0,_json_lines_js__WEBPACK_IMPORTED_MODULE_5__/* .member */ .Dc)(entry, "version");
        if (name?.kind !== "string" || !name.value.trim())
            return [];
        return [
            {
                name: name.value,
                version: version?.value.kind === "string" ? version.value.value : "",
                line: version?.keyLine ?? name.line,
            },
        ];
    });
}
/** The top-level packageManager is a single name@version string, unlike devEngines.packageManager. */
function bunPackageManager(contents) {
    if (!contents.includes('"packageManager"') && !contents.includes("\\"))
        return [];
    const field = (0,_json_lines_js__WEBPACK_IMPORTED_MODULE_5__/* .member */ .Dc)((0,_json_lines_js__WEBPACK_IMPORTED_MODULE_5__/* .readJsonLines */ .sS)(contents, { comments: false }), "packageManager");
    if (field?.value.kind !== "string" || !field.value.value.startsWith("bun@"))
        return [];
    const version = field.value.value.slice("bun@".length);
    return semver__WEBPACK_IMPORTED_MODULE_3__.valid(version) ? [{ name: "bun", version, line: field.keyLine }] : [];
}
/** Apply Ebb's Deno and Bun runtime rules to devEngines and packageManager pins. */
async function otherDevEngineFindings(path, contents, unclassified) {
    const runtimes = devEngineEntries(contents, "runtime").filter(({ name }) => name !== "node" && name !== "nodejs");
    const managers = devEngineEntries(contents, "packageManager");
    const entries = [
        ...runtimes.map((entry) => ({ ...entry, section: "devEngines.runtime" })),
        ...managers.map((entry) => ({ ...entry, section: "devEngines.packageManager" })),
        ...bunPackageManager(contents).map((entry) => ({ ...entry, section: "packageManager" })),
    ];
    const findings = [];
    const rules = entries.some(({ name }) => name === "bun" || name === "deno")
        ? (0,_velella_ebb_registry__WEBPACK_IMPORTED_MODULE_1__/* .validateRegistryV2 */ .mG)(await (0,_ebb_data_js__WEBPACK_IMPORTED_MODULE_0__/* .loadDataFile */ .Fn)("registry/deno.json")).rules
        : [];
    for (const { name, version, line, section } of entries) {
        const purl = name === "bun" || name === "deno" ? `pkg:generic/${name}` : name;
        const candidates = rules.filter((rule) => rule.purl === purl);
        const exact = semver__WEBPACK_IMPORTED_MODULE_3__.valid(version);
        if (!exact || candidates.length === 0) {
            unclassified.push((0,_version_files_mise_js__WEBPACK_IMPORTED_MODULE_4__/* .noVersionData */ .SH)(path, line, purl, version ? `${name}@${version}` : name));
            continue;
        }
        const rule = candidates.find((candidate) => (0,_velella_ebb_purl__WEBPACK_IMPORTED_MODULE_2__/* .versContains */ .K$)(candidate.vers, exact));
        if (rule)
            findings.push((0,_rule_finding_js__WEBPACK_IMPORTED_MODULE_6__/* .ruleFinding */ .Ex)(rule, path, line, `${section} pins ${name} ${version}. ${rule.summary}`));
    }
    return findings;
}
//# sourceMappingURL=dev-engines.js.map
__webpack_async_result__();
} catch(e) { __webpack_async_result__(e); } });

/***/ }),

/***/ 19013:
/***/ ((__unused_webpack___webpack_module__, __webpack_exports__, __webpack_require__) => {

/* harmony export */ __webpack_require__.d(__webpack_exports__, {
/* harmony export */   A: () => (/* binding */ runtimeRuleContext),
/* harmony export */   D: () => (/* binding */ matchingRuntimeRules)
/* harmony export */ });
/* harmony import */ var semver__WEBPACK_IMPORTED_MODULE_0__ = __webpack_require__(62088);

/** Up to this line the detector has always listed every end-of-life line a range allows. */
const LEGACY_MAXIMUM_MAJOR = 20;
/**
 * The end-of-life candidates a declaration allows. A range whose lowest allowed version is at or below
 * Node.js 20 lists every line up to 20, as it always has. A range whose lowest version is a newer line is
 * checked against the newer lines too (up to `newestRuleMajor`) only if that floor line is itself end-of-life:
 * `>=21` is a problem, but `>=22` and `>=24` have supported floors, so the end-of-life lines 23 and 25 they
 * also allow are not a problem with the declaration. A scheduled line (announced end, not yet reached) is
 * reported only for a declaration whose lowest allowed version is that line and that allows nothing newer
 * (`^22`, `22.x`, a pinned `22`), never for a range such as `>=22` that merely allows it, and never extends
 * the end-of-life candidates (`hasRule` and `newestRuleMajor` ignore it).
 */
function runtimeMajors(value, newestRuleMajor, hasRule, scheduledMajors = []) {
    const range = semver__WEBPACK_IMPORTED_MODULE_0__.validRange(value);
    if (!range) {
        const direct = /^(?:v)?(\d+)(?:\.\d+){0,2}$/.exec(value.trim());
        return direct?.[1] ? [Number.parseInt(direct[1], 10)] : [];
    }
    const floor = semver__WEBPACK_IMPORTED_MODULE_0__.minVersion(range)?.major ?? 0;
    // Past Node.js 20 only a floor that is itself end-of-life (a line with a rule) makes the declaration a problem.
    const maximum = floor > LEGACY_MAXIMUM_MAJOR ? (hasRule(floor) ? newestRuleMajor : LEGACY_MAXIMUM_MAJOR) : LEGACY_MAXIMUM_MAJOR;
    const candidates = Array.from({ length: maximum + 1 }, (_, index) => index);
    const ended = candidates.filter((major) => hasRule(major) && semver__WEBPACK_IMPORTED_MODULE_0__.intersects(range, `${major}.x`));
    return [
        ...ended,
        ...scheduledMajors.filter((major) => major === floor &&
            !ended.includes(major) &&
            semver__WEBPACK_IMPORTED_MODULE_0__.intersects(range, `${major}.x`) &&
            !semver__WEBPACK_IMPORTED_MODULE_0__.intersects(range, `>=${major + 1}.0.0`)),
    ];
}
function ruleForMajor(rules, major) {
    return rules.find((rule) => rule.major === major || (rule.maximumMajor !== undefined && major <= rule.maximumMajor));
}
function runtimeRuleContext(nodeRules) {
    const endedRules = nodeRules.filter((rule) => !rule.scheduled);
    const scheduledMajors = nodeRules.flatMap((rule) => (rule.scheduled && rule.major !== undefined ? [rule.major] : []));
    const newestRuleMajor = Math.max(0, ...endedRules.map((rule) => rule.major ?? 0));
    return { endedRules, scheduledMajors, newestRuleMajor };
}
/** Match a manifest range or lock to the same Node release lines in both forecast entry points. */
function matchingRuntimeRules(value, rules, { endedRules, scheduledMajors, newestRuleMajor }, includeScheduled = true) {
    const majors = runtimeMajors(value, newestRuleMajor, (major) => ruleForMajor(endedRules, major) !== undefined, includeScheduled ? scheduledMajors : []);
    return majors.flatMap((major) => {
        const rule = ruleForMajor(rules, major);
        return rule ? [{ rule, major }] : [];
    });
}
//# sourceMappingURL=runtime-rules.js.map

/***/ }),

/***/ 62171:
/***/ ((__webpack_module__, __webpack_exports__, __webpack_require__) => {

__webpack_require__.a(__webpack_module__, async (__webpack_handle_async_dependencies__, __webpack_async_result__) => { try {
/* harmony export */ __webpack_require__.d(__webpack_exports__, {
/* harmony export */   judgeRuntimeDeclarations: () => (/* binding */ judgeRuntimeDeclarations),
/* harmony export */   runtimeFindings: () => (/* binding */ runtimeFindings),
/* harmony export */   runtimeRuleContext: () => (/* reexport safe */ _runtime_rules_js__WEBPACK_IMPORTED_MODULE_6__.A),
/* harmony export */   toolRuntimeDeclarations: () => (/* binding */ toolRuntimeDeclarations)
/* harmony export */ });
/* harmony import */ var node_path__WEBPACK_IMPORTED_MODULE_0__ = __webpack_require__(76760);
/* harmony import */ var semver__WEBPACK_IMPORTED_MODULE_1__ = __webpack_require__(62088);
/* harmony import */ var _paths_js__WEBPACK_IMPORTED_MODULE_2__ = __webpack_require__(63225);
/* harmony import */ var _version_files_mise_js__WEBPACK_IMPORTED_MODULE_3__ = __webpack_require__(80848);
/* harmony import */ var _version_files_tool_versions_js__WEBPACK_IMPORTED_MODULE_8__ = __webpack_require__(2812);
/* harmony import */ var _dev_engines_js__WEBPACK_IMPORTED_MODULE_4__ = __webpack_require__(32734);
/* harmony import */ var _manifest_js__WEBPACK_IMPORTED_MODULE_7__ = __webpack_require__(69182);
/* harmony import */ var _read_optional_js__WEBPACK_IMPORTED_MODULE_5__ = __webpack_require__(40262);
/* harmony import */ var _runtime_rules_js__WEBPACK_IMPORTED_MODULE_6__ = __webpack_require__(19013);
var __webpack_async_dependencies__ = __webpack_handle_async_dependencies__([_dev_engines_js__WEBPACK_IMPORTED_MODULE_4__]);
_dev_engines_js__WEBPACK_IMPORTED_MODULE_4__ = (__webpack_async_dependencies__.then ? (await __webpack_async_dependencies__)() : __webpack_async_dependencies__)[0];










const NODE_PURL = "pkg:generic/nodejs";
const MISE_PARSERS = new Map([
    [
        NODE_PURL,
        ({ value, line }) => /^v?\d+(?:\.\d+){0,2}$/.test(value) || semver__WEBPACK_IMPORTED_MODULE_1__.valid(value) ? [{ value, line }] : [],
    ],
]);
function manifestRuntimeDeclarations(path, contents, manifest) {
    const declarations = [];
    if (manifest.engines?.node) {
        declarations.push({
            path,
            line: (0,_manifest_js__WEBPACK_IMPORTED_MODULE_7__/* .declarationLine */ .Bi)(contents, "engines", "node"),
            value: manifest.engines.node,
            kind: "compatibility range",
        });
    }
    if (manifest.volta?.node) {
        declarations.push({
            path,
            line: (0,_manifest_js__WEBPACK_IMPORTED_MODULE_7__/* .declarationLine */ .Bi)(contents, "volta", "node"),
            value: manifest.volta.node,
            kind: "pinned runtime",
        });
    }
    return declarations;
}
function declarationFinding(root, declaration, rule, detectedMajor) {
    const severity = declaration.kind === "pinned runtime" || rule.scheduled ? rule.severity : "medium";
    return {
        id: `${rule.id}:${(0,_paths_js__WEBPACK_IMPORTED_MODULE_2__/* .relativePosix */ .Yn)(root, declaration.path)}:${declaration.line}`,
        ruleId: rule.id,
        title: rule.title,
        summary: `${declaration.kind} ${declaration.value} includes Node.js ${detectedMajor}. ${rule.summary}`,
        severity,
        confidence: declaration.kind === "compatibility range" ? "range" : "exact",
        location: { path: (0,_paths_js__WEBPACK_IMPORTED_MODULE_2__/* .relativePosix */ .Yn)(root, declaration.path), line: declaration.line },
        ...(rule.replacement ? { replacement: rule.replacement } : {}),
        ...(rule.deadline ? { deadline: rule.deadline } : {}),
        ...(rule.migration ? { migration: rule.migration } : {}),
        sources: rule.sources,
    };
}
async function runtimeDeclarations(root, project, unclassified) {
    const declarations = project
        ? manifestRuntimeDeclarations(project.manifestPath, project.contents, project.manifest)
        : [];
    if (project) {
        for (const filename of [".nvmrc", ".node-version"]) {
            const path = (0,node_path__WEBPACK_IMPORTED_MODULE_0__.resolve)(root, project.directory, filename);
            const value = (await (0,_read_optional_js__WEBPACK_IMPORTED_MODULE_5__/* .readOptional */ .T)(path))?.trim();
            if (value)
                declarations.push({ path, line: 1, value, kind: "pinned runtime" });
        }
        for (const { name, version, line } of (0,_dev_engines_js__WEBPACK_IMPORTED_MODULE_4__/* .devEngineEntries */ ._)(project.contents, "runtime")) {
            if (name !== "node" && name !== "nodejs")
                continue;
            if (!version.trim() || !semver__WEBPACK_IMPORTED_MODULE_1__.validRange(version)) {
                unclassified.push((0,_version_files_mise_js__WEBPACK_IMPORTED_MODULE_3__/* .noVersionData */ .SH)((0,_paths_js__WEBPACK_IMPORTED_MODULE_2__/* .relativePosix */ .Yn)(root, project.manifestPath), line, NODE_PURL, version || name));
            }
            else {
                declarations.push({ path: project.manifestPath, line, value: version, kind: "compatibility range" });
            }
        }
    }
    declarations.push(...(await toolRuntimeDeclarations(root, project?.directory ?? "", unclassified)));
    return declarations;
}
async function toolRuntimeDeclarations(root, directory, unclassified) {
    const declarations = [];
    const asdf = (0,node_path__WEBPACK_IMPORTED_MODULE_0__.resolve)(root, directory, ".tool-versions");
    for (const { tool, versions, line } of (0,_version_files_tool_versions_js__WEBPACK_IMPORTED_MODULE_8__/* .parseToolVersionEntries */ .E)((await (0,_read_optional_js__WEBPACK_IMPORTED_MODULE_5__/* .readOptional */ .T)(asdf)) ?? "")) {
        if (tool !== "nodejs")
            continue;
        for (const value of versions) {
            if (/^v?\d+(?:\.\d+){0,2}$/.test(value))
                declarations.push({ path: asdf, line, value, kind: "pinned runtime" });
        }
    }
    for (const filename of _version_files_mise_js__WEBPACK_IMPORTED_MODULE_3__/* .MISE_FILES */ .L8) {
        const path = (0,node_path__WEBPACK_IMPORTED_MODULE_0__.resolve)(root, directory, filename);
        const contents = await (0,_read_optional_js__WEBPACK_IMPORTED_MODULE_5__/* .readOptional */ .T)(path);
        if (contents === undefined)
            continue;
        for (const pin of (0,_version_files_mise_js__WEBPACK_IMPORTED_MODULE_3__/* .miseDeclarations */ .uX)((0,_paths_js__WEBPACK_IMPORTED_MODULE_2__/* .relativePosix */ .Yn)(root, path), contents, MISE_PARSERS, unclassified))
            declarations.push({ ...pin, path, kind: "pinned runtime" });
    }
    return declarations;
}
async function runtimeFindings(root, project, nodeRules, context, seen, unclassified) {
    const declarations = await runtimeDeclarations(root, project, unclassified);
    const findings = project
        ? await (0,_dev_engines_js__WEBPACK_IMPORTED_MODULE_4__/* .otherDevEngineFindings */ .K)((0,_paths_js__WEBPACK_IMPORTED_MODULE_2__/* .relativePosix */ .Yn)(root, project.manifestPath), project.contents, unclassified)
        : [];
    return [...findings, ...judgeRuntimeDeclarations(root, declarations, nodeRules, context, seen)];
}
function judgeRuntimeDeclarations(root, declarations, nodeRules, context, seen) {
    const findings = [];
    for (const declaration of declarations) {
        const matches = (0,_runtime_rules_js__WEBPACK_IMPORTED_MODULE_6__/* .matchingRuntimeRules */ .D)(declaration.value, nodeRules, context, (0,node_path__WEBPACK_IMPORTED_MODULE_0__.basename)(declaration.path) !== ".tool-versions");
        for (const { rule, major } of matches) {
            const key = `${rule.id}:${declaration.path}:${declaration.line}`;
            if (seen.has(key))
                continue;
            findings.push(declarationFinding(root, declaration, rule, major));
            seen.add(key);
        }
    }
    return findings;
}
//# sourceMappingURL=runtime.js.map
__webpack_async_result__();
} catch(e) { __webpack_async_result__(e); } });

/***/ })

};
