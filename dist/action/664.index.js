export const id = 664;
export const ids = [664];
export const modules = {

/***/ 43098:
/***/ ((__unused_webpack___webpack_module__, __webpack_exports__, __webpack_require__) => {

/* harmony export */ __webpack_require__.d(__webpack_exports__, {
/* harmony export */   VV: () => (/* binding */ lockfilePath),
/* harmony export */   cF: () => (/* binding */ canonicalPin),
/* harmony export */   qt: () => (/* binding */ parseActionsLockfile)
/* harmony export */ });
/* harmony import */ var yaml__WEBPACK_IMPORTED_MODULE_0__ = __webpack_require__(38815);

const lockfilePath = ".github/workflows/actions.lock";
const pin = /^([^/@:\s]+\/[^/@:\s]+)@([^:\s]+)$/;
const commit = /^sha1-([a-f0-9]{40})$/i;
const maxBytes = 2 * 1024 * 1024;
function canonicalPin(value) {
    const match = pin.exec(value);
    return match?.[1] ? `${match[1].toLowerCase()}@${match[2]}` : undefined;
}
function readPins(node) {
    if (!(0,yaml__WEBPACK_IMPORTED_MODULE_0__/* .isSeq */ .oP)(node))
        return undefined;
    const keys = new Set();
    for (const item of node.items) {
        const key = (0,yaml__WEBPACK_IMPORTED_MODULE_0__/* .isScalar */ .jn)(item) && typeof item.value === "string" ? canonicalPin(item.value) : undefined;
        if (!key || keys.has(key))
            return undefined;
        keys.add(key);
    }
    return keys;
}
function readWorkflows(node) {
    const workflows = new Map();
    if (node === undefined)
        return workflows;
    if (!(0,yaml__WEBPACK_IMPORTED_MODULE_0__/* .isMap */ .jh)(node))
        return undefined;
    for (const { key, value } of node.items) {
        if (!(0,yaml__WEBPACK_IMPORTED_MODULE_0__/* .isScalar */ .jn)(key) || typeof key.value !== "string" || !/^\.github\/workflows\/[^/]+\.ya?ml$/i.test(key.value)) {
            return undefined;
        }
        const keys = readPins(value);
        if (!keys)
            return undefined;
        workflows.set(key.value, keys);
    }
    return workflows;
}
function numericId(value) {
    return typeof value === "number" && Number.isSafeInteger(value) && value > 0 ? value : undefined;
}
function commitLocation(node, lines) {
    if (!(0,yaml__WEBPACK_IMPORTED_MODULE_0__/* .isScalar */ .jn)(node) || typeof node.value !== "string" || !node.range)
        return undefined;
    const sha = commit.exec(node.value)?.[1];
    if (!sha || /^0+$/.test(sha))
        return undefined;
    return { commit: sha.toLowerCase(), line: lines.linePos(node.range[0]).line };
}
function validHostname(value) {
    return (value === undefined ||
        (typeof value === "string" && /^(?:github\.com|[a-z0-9](?:[a-z0-9-]{0,61}[a-z0-9])?\.ghe\.com)$/.test(value)));
}
function readEntry(node, lines) {
    const ref = node.get("ref");
    const ownerId = numericId(node.get("owner_id"));
    const repoId = numericId(node.get("repo_id"));
    const hostname = node.get("hostname");
    const hash = commitLocation(node.get("commit", true), lines);
    if (!validHostname(hostname) || !hash || typeof ref !== "string" || !ref.trim())
        return undefined;
    const uses = node.has("uses") ? readPins(node.get("uses", true)) : new Set();
    if (!uses || ownerId === undefined || repoId === undefined)
        return undefined;
    return {
        ...hash,
        ref,
        ownerId,
        repoId,
        uses: [...uses].sort(),
        ...(typeof hostname === "string" ? { hostname } : {}),
    };
}
function readDependencies(node, lines) {
    const dependencies = new Map();
    if (node === undefined)
        return dependencies;
    if (!(0,yaml__WEBPACK_IMPORTED_MODULE_0__/* .isMap */ .jh)(node))
        return undefined;
    for (const { key, value } of node.items) {
        const name = (0,yaml__WEBPACK_IMPORTED_MODULE_0__/* .isScalar */ .jn)(key) && typeof key.value === "string" ? canonicalPin(key.value) : undefined;
        if (!name || dependencies.has(name) || !(0,yaml__WEBPACK_IMPORTED_MODULE_0__/* .isMap */ .jh)(value))
            return undefined;
        const entry = readEntry(value, lines);
        if (!entry)
            return undefined;
        dependencies.set(name, entry);
    }
    return dependencies;
}
function parseActionsLockfile(contents) {
    if (contents === undefined)
        return { status: "missing" };
    if (Buffer.byteLength(contents) > maxBytes)
        return { status: "invalid" };
    const lines = new yaml__WEBPACK_IMPORTED_MODULE_0__/* .LineCounter */ .HN();
    const document = (0,yaml__WEBPACK_IMPORTED_MODULE_0__/* .parseDocument */ .Tp)(contents, { lineCounter: lines, prettyErrors: false });
    if (document.errors.length || !(0,yaml__WEBPACK_IMPORTED_MODULE_0__/* .isMap */ .jh)(document.contents))
        return { status: "invalid" };
    const root = document.contents;
    if (root.items.some(({ key }) => !(0,yaml__WEBPACK_IMPORTED_MODULE_0__/* .isScalar */ .jn)(key) || !["version", "workflows", "dependencies"].includes(String(key.value)))) {
        return { status: "invalid" };
    }
    const version = root.get("version");
    if (typeof version !== "string")
        return { status: "invalid" };
    if (version !== "v0.0.3")
        return { status: "unsupported" };
    const workflows = readWorkflows(root.get("workflows", true));
    const dependencies = readDependencies(root.get("dependencies", true), lines);
    return workflows && dependencies ? { status: "parsed", workflows, dependencies } : { status: "invalid" };
}
//# sourceMappingURL=reader.js.map

/***/ }),

/***/ 8283:
/***/ ((__unused_webpack___webpack_module__, __webpack_exports__, __webpack_require__) => {

/* harmony export */ __webpack_require__.d(__webpack_exports__, {
/* harmony export */   m: () => (/* binding */ evaluateCiDecision)
/* harmony export */ });
/* harmony import */ var _domain_js__WEBPACK_IMPORTED_MODULE_0__ = __webpack_require__(82793);

function meetsSeverity(severity, threshold) {
    return _domain_js__WEBPACK_IMPORTED_MODULE_0__/* .severityValues */ .Ss.indexOf(severity) >= _domain_js__WEBPACK_IMPORTED_MODULE_0__/* .severityValues */ .Ss.indexOf(threshold);
}
function evaluate(evidence, policy, enforceThreshold) {
    if (policy.mode === "observe")
        return { status: "report-only", reason: "observe-policy" };
    if (policy.mode === "protect") {
        const blocked = (evidence.introducedPolicyViolations ?? 0) > 0 ||
            evidence.introduced.some(({ eligible, severity }) => eligible && meetsSeverity(severity, policy.threshold));
        return blocked
            ? { status: "policy-fail", reason: "qualifying-new-finding" }
            : { status: "pass", reason: "protect-pass" };
    }
    const scope = [...evidence.introduced, ...evidence.existing];
    const blocked = evidence.policyViolations > 0 ||
        (enforceThreshold !== "none" &&
            scope.some(({ eligible, severity }) => eligible && meetsSeverity(severity, enforceThreshold)));
    return blocked ? { status: "policy-fail", reason: "enforce-violation" } : { status: "pass", reason: "enforce-pass" };
}
function evaluateCiDecision(evidence, policy, enforceThreshold, context) {
    const valid = !("unavailable" in evidence);
    const { status, reason } = valid
        ? evaluate(evidence, policy, enforceThreshold)
        : {
            status: evidence.unavailable,
            reason: evidence.reason,
        };
    const exitCode = { pass: 0, "report-only": 0, "policy-fail": 1, inconclusive: 3, error: 5 };
    return {
        schemaVersion: "offing.ci-decision.v1",
        policy,
        status,
        exitCode: exitCode[status],
        reason,
        ...(context ? { context } : {}),
        findings: {
            introduced: valid ? evidence.introduced.map(({ id }) => id) : [],
            existing: valid ? evidence.existing.map(({ id }) => id) : [],
            resolved: valid ? evidence.resolved : [],
        },
    };
}
//# sourceMappingURL=evaluate.js.map

/***/ }),

/***/ 13529:
/***/ ((__webpack_module__, __webpack_exports__, __webpack_require__) => {

__webpack_require__.a(__webpack_module__, async (__webpack_handle_async_dependencies__, __webpack_async_result__) => { try {
/* harmony export */ __webpack_require__.d(__webpack_exports__, {
/* harmony export */   x: () => (/* binding */ evaluateCiEvidence)
/* harmony export */ });
/* unused harmony export collectCiEvidence */
/* harmony import */ var _baseline_js__WEBPACK_IMPORTED_MODULE_0__ = __webpack_require__(60118);
/* harmony import */ var _config_js__WEBPACK_IMPORTED_MODULE_1__ = __webpack_require__(19275);
/* harmony import */ var _diff_js__WEBPACK_IMPORTED_MODULE_2__ = __webpack_require__(82114);
/* harmony import */ var _fix_index_js__WEBPACK_IMPORTED_MODULE_3__ = __webpack_require__(8557);
/* harmony import */ var _policy_js__WEBPACK_IMPORTED_MODULE_4__ = __webpack_require__(11955);
var __webpack_async_dependencies__ = __webpack_handle_async_dependencies__([_baseline_js__WEBPACK_IMPORTED_MODULE_0__, _config_js__WEBPACK_IMPORTED_MODULE_1__, _diff_js__WEBPACK_IMPORTED_MODULE_2__, _fix_index_js__WEBPACK_IMPORTED_MODULE_3__, _policy_js__WEBPACK_IMPORTED_MODULE_4__]);
([_baseline_js__WEBPACK_IMPORTED_MODULE_0__, _config_js__WEBPACK_IMPORTED_MODULE_1__, _diff_js__WEBPACK_IMPORTED_MODULE_2__, _fix_index_js__WEBPACK_IMPORTED_MODULE_3__, _policy_js__WEBPACK_IMPORTED_MODULE_4__] = __webpack_async_dependencies__.then ? (await __webpack_async_dependencies__)() : __webpack_async_dependencies__);





async function collectCiEvidence(base, head, setup) {
    return (await evaluateCiEvidence(base, head, setup, true)).evidence;
}
async function evaluateCiEvidence(base, head, setup, planFixes = false) {
    const before = (0,_config_js__WEBPACK_IMPORTED_MODULE_1__/* .applyIgnore */ .P$)(base, setup.config?.ignore ?? []);
    const after = (0,_config_js__WEBPACK_IMPORTED_MODULE_1__/* .applyIgnore */ .P$)(head, setup.config?.ignore ?? []);
    const { introduced, fixed } = (0,_diff_js__WEBPACK_IMPORTED_MODULE_2__/* .compareFindings */ .Eg)(before.findings, after.findings);
    const added = new Set(introduced);
    const suppression = setup.baseline
        ? (0,_baseline_js__WEBPACK_IMPORTED_MODULE_0__/* .evaluateBaseline */ .TR)(after, setup.baseline, { today: setup.today, ...setup.baselineOptions })
        : undefined;
    const scoped = suppression?.result ?? after;
    const policyResult = await (0,_policy_js__WEBPACK_IMPORTED_MODULE_4__/* .applyRepositoryPolicy */ .Lf)(scoped, setup.policy, setup.today, setup.rules, setup.includePredictions === false ? undefined : {});
    const scopedFindings = new Set(scoped.findings);
    const fixable = planFixes ? await fixableFindings(scoped) : new Set();
    const describe = (finding) => ({
        id: (0,_baseline_js__WEBPACK_IMPORTED_MODULE_0__/* .findingFingerprint */ .ix)(finding),
        severity: finding.severity,
        fixable: fixable.has(finding),
        eligible: scopedFindings.has(finding) && !excepted(finding, setup),
    });
    const violations = policyResult.policy?.violations ?? [];
    const expiredFailure = Number((0,_baseline_js__WEBPACK_IMPORTED_MODULE_0__/* .expiredSuppressionsFail */ .aT)(setup.baselineOptions?.onExpired, suppression?.expired ?? []));
    const introducedIds = new Set(introduced.map(({ id }) => id));
    const evidence = {
        introduced: introduced.map(describe),
        existing: after.findings.filter((finding) => !added.has(finding)).map(describe),
        resolved: fixed.map(_baseline_js__WEBPACK_IMPORTED_MODULE_0__/* .findingFingerprint */ .ix),
        policyViolations: violations.length + expiredFailure,
        ...(setup.enforceIntroducedRules
            ? {
                introducedPolicyViolations: violations.filter((violation) => introducedIds.has(violation.findingId)).length + expiredFailure,
            }
            : {}),
    };
    return { evidence, report: policyResult };
}
function excepted(finding, setup) {
    const match = (0,_policy_js__WEBPACK_IMPORTED_MODULE_4__/* .matchingPolicyException */ .Xr)(setup.policy?.exceptions ?? [], finding.detector, finding.ruleId, finding.location.path, setup.today);
    return match !== undefined && match.expires >= setup.today;
}
async function fixableFindings(result) {
    const fixable = new Set();
    if (result.findings.length === 0)
        return fixable;
    const { patches } = await (0,_fix_index_js__WEBPACK_IMPORTED_MODULE_3__.planFixReport)(result);
    const paths = new Set(patches.map(({ path }) => path));
    for (const finding of result.findings) {
        if (!paths.has(finding.location.path))
            continue;
        const available = _fix_index_js__WEBPACK_IMPORTED_MODULE_3__/* .fixers */ .cF.filter((fixer) => fixer.covers?.(finding) !== false);
        const individual = await (0,_fix_index_js__WEBPACK_IMPORTED_MODULE_3__.planFixReport)({ ...result, findings: [finding] }, available);
        if (individual.patches.length > 0)
            fixable.add(finding);
    }
    return fixable;
}
//# sourceMappingURL=evidence.js.map
__webpack_async_result__();
} catch(e) { __webpack_async_result__(e); } });

/***/ }),

/***/ 83503:
/***/ ((__unused_webpack___webpack_module__, __webpack_exports__, __webpack_require__) => {

/* harmony export */ __webpack_require__.d(__webpack_exports__, {
/* harmony export */   w: () => (/* binding */ githubRefs)
/* harmony export */ });
function property(value, key) {
    return typeof value === "object" && value !== null && Object.hasOwn(value, key) ? Reflect.get(value, key) : undefined;
}
function sha(value, key) {
    const ref = property(value, key);
    return typeof ref === "string" ? ref : undefined;
}
function githubRefs(name, payload) {
    const provider = "github";
    switch (name) {
        case "pull_request":
        case "pull_request_target": {
            const pr = property(payload, "pull_request");
            const base = property(pr, "base");
            const head = property(pr, "head");
            const baseName = property(property(base, "repo"), "full_name");
            const headName = property(property(head, "repo"), "full_name");
            const fork = headName !== undefined && baseName !== undefined && headName !== baseName;
            return {
                provider,
                event: fork ? "fork-pull-request" : "pull-request",
                base: sha(base, "sha"),
                head: sha(head, "sha"),
            };
        }
        case "merge_group": {
            const group = property(payload, "merge_group");
            return { provider, event: "merge-group", base: sha(group, "base_sha"), head: sha(group, "head_sha") };
        }
        case "push":
            return {
                provider,
                event: "push",
                base: sha(payload, "before"),
                head: sha(payload, "after"),
                forced: property(payload, "forced") === true,
                deleted: property(payload, "deleted") === true,
            };
        default:
            return { provider, event: "unsupported", base: undefined, head: undefined };
    }
}
//# sourceMappingURL=github.js.map

/***/ }),

/***/ 92290:
/***/ ((__webpack_module__, __webpack_exports__, __webpack_require__) => {

__webpack_require__.a(__webpack_module__, async (__webpack_handle_async_dependencies__, __webpack_async_result__) => { try {
/* harmony export */ __webpack_require__.d(__webpack_exports__, {
/* harmony export */   Lo: () => (/* binding */ failedCiGate),
/* harmony export */   dS: () => (/* binding */ runCiGate)
/* harmony export */ });
/* unused harmony export ciPolicy */
/* harmony import */ var _velella_ebb_registry__WEBPACK_IMPORTED_MODULE_0__ = __webpack_require__(97770);
/* harmony import */ var _ci_incremental_review_affected_js__WEBPACK_IMPORTED_MODULE_1__ = __webpack_require__(66264);
/* harmony import */ var _ci_incremental_review_refs_js__WEBPACK_IMPORTED_MODULE_2__ = __webpack_require__(97966);
/* harmony import */ var _diff_js__WEBPACK_IMPORTED_MODULE_3__ = __webpack_require__(82114);
/* harmony import */ var _evaluate_js__WEBPACK_IMPORTED_MODULE_4__ = __webpack_require__(8283);
/* harmony import */ var _refs_js__WEBPACK_IMPORTED_MODULE_5__ = __webpack_require__(58190);
/* harmony import */ var _scan_js__WEBPACK_IMPORTED_MODULE_6__ = __webpack_require__(621);
var __webpack_async_dependencies__ = __webpack_handle_async_dependencies__([_velella_ebb_registry__WEBPACK_IMPORTED_MODULE_0__, _ci_incremental_review_affected_js__WEBPACK_IMPORTED_MODULE_1__, _ci_incremental_review_refs_js__WEBPACK_IMPORTED_MODULE_2__, _diff_js__WEBPACK_IMPORTED_MODULE_3__, _refs_js__WEBPACK_IMPORTED_MODULE_5__, _scan_js__WEBPACK_IMPORTED_MODULE_6__]);
([_velella_ebb_registry__WEBPACK_IMPORTED_MODULE_0__, _ci_incremental_review_affected_js__WEBPACK_IMPORTED_MODULE_1__, _ci_incremental_review_refs_js__WEBPACK_IMPORTED_MODULE_2__, _diff_js__WEBPACK_IMPORTED_MODULE_3__, _refs_js__WEBPACK_IMPORTED_MODULE_5__, _scan_js__WEBPACK_IMPORTED_MODULE_6__] = __webpack_async_dependencies__.then ? (await __webpack_async_dependencies__)() : __webpack_async_dependencies__);







function ciPolicy(mode, threshold) {
    if (mode === "protect" && threshold !== "none")
        return { id: mode, mode, threshold };
    if (mode === "protect")
        throw new Error("Protect requires a severity threshold.");
    return { id: mode, mode };
}
function eventScope({ event, base, head, fullScan }, range) {
    return {
        provider: event.provider,
        event: event.event,
        comparison: range.kind === "range" ? "commit-pair" : range.kind === "full" ? "full" : "unavailable",
        baseSource: fullScan ? "none" : base ? "explicit" : event.base ? "provider" : "none",
        headSource: head ? "explicit" : event.head ? "provider" : fullScan ? "checkout" : "none",
        forcePush: range.kind === "range" ? range.forcePush : null,
        ...(range.kind === "range" || range.kind === "full" ? { head: range.head } : {}),
    };
}
function mergeCoverage(base, head) {
    const values = (field) => [...new Set([...(base.coverage?.[field] ?? []), ...(head.coverage?.[field] ?? [])])].sort();
    return {
        ecosystems: values("ecosystems"),
        filesRead: values("filesRead"),
        unsupportedFiles: values("unsupportedFiles"),
        truncated: Boolean(base.coverage?.truncated || head.coverage?.truncated),
    };
}
function missingCoverage(base, head, coverage) {
    if (coverage.truncated)
        return { unavailable: "inconclusive", reason: "scan-coverage-truncated" };
    if (base.findings.length || head.findings.length)
        return undefined;
    if (coverage.unsupportedFiles.length)
        return { unavailable: "inconclusive", reason: "unsupported-detector-inputs" };
    if (!coverage.ecosystems.length)
        return { unavailable: "inconclusive", reason: "no-detector-inputs" };
    return undefined;
}
function failedCiGate(options, reason, detail) {
    const { mode, threshold } = options;
    // Retain a schema-valid description even when the requested Protect threshold was invalid.
    const policy = ciPolicy(mode, mode === "protect" && threshold === "none" ? "high" : (threshold ?? "high"));
    return {
        decision: {
            ...(0,_evaluate_js__WEBPACK_IMPORTED_MODULE_4__/* .evaluateCiDecision */ .m)({ unavailable: "error", reason }, policy, "high"),
            event: eventScope(options, { kind: "error", reason }),
        },
        ...(detail ? { detail } : {}),
    };
}
function resolveScope(root, options) {
    try {
        if ((0,_diff_js__WEBPACK_IMPORTED_MODULE_3__/* .git */ .$Y)(root, ["rev-parse", "--show-prefix"]).toString().trim() !== "") {
            return { kind: "error", reason: "repository-root-required" };
        }
    }
    catch (error) {
        if (error instanceof _diff_js__WEBPACK_IMPORTED_MODULE_3__/* .DiffError */ .a2)
            return { kind: "error", reason: "git-repository-required" };
        throw error;
    }
    if (options.event.event === "unsupported" && !options.fullScan && !(options.base && options.head)) {
        return { kind: "inconclusive", reason: "unsupported-event" };
    }
    return options.incremental
        ? (0,_ci_incremental_review_refs_js__WEBPACK_IMPORTED_MODULE_2__/* .fetchCiRefs */ .V)(root, options.event, options).range
        : (0,_refs_js__WEBPACK_IMPORTED_MODULE_5__/* .resolveCiRange */ .k)(root, options.event, options);
}
function missingEvidence(options, range, scan) {
    if (range.kind === "full" && options.mode === "protect") {
        return { unavailable: "inconclusive", reason: "protect-requires-base" };
    }
    return missingCoverage(scan.before, scan.after, mergeCoverage(scan.before, scan.after));
}
function incrementalEvidence(range, scan, fallback) {
    const { plan, provenance, policyDigest } = scan;
    if (plan?.mode !== "incremental" || range.kind !== "range") {
        const reasons = fallback ? [fallback] : plan?.mode === "full" ? plan.reasons : ["no-base"];
        return { mode: "full", reasons };
    }
    return {
        mode: "incremental",
        reasons: [],
        files: plan.files,
        jobs: plan.jobs,
        scopeKey: (0,_ci_incremental_review_affected_js__WEBPACK_IMPORTED_MODULE_1__/* .decisionScopeKey */ .O0)({
            content: [range.base, range.head],
            contract: "offing.ci-decision.v1",
            offingVersion: provenance.engineVersion,
            ebbDataVersion: provenance.ebbDataVersion,
            policyDigest,
        }),
    };
}
/** Only Protect can use a partial scan: it decides from what the change introduced, not from existing findings. */
async function scanRange(options, range, today) {
    const started = performance.now();
    const partialAllowed = options.mode === "protect";
    let fallback = options.incremental && !partialAllowed ? "mode-needs-full-evidence" : undefined;
    const run = (incremental) => (0,_scan_js__WEBPACK_IMPORTED_MODULE_6__/* .scanCiRange */ .F)(options.root, range, { ...options, today, incremental });
    let scan = await run(options.incremental && partialAllowed);
    if (scan.plan?.mode === "incremental" && missingEvidence(options, range, scan)) {
        fallback = "partial-scan-inconclusive";
        scan = await run(false);
    }
    const incremental = options.incremental
        ? { ...incrementalEvidence(range, scan, fallback), durationMs: Math.round(performance.now() - started) }
        : undefined;
    return { scan, incremental };
}
async function evaluateRange(options, range, threshold, today, event) {
    const { mode } = options;
    const { scan, incremental } = await scanRange(options, range, today);
    const { before, after, evidence, report, provenance, policyDigest, configuredThreshold } = scan;
    const effectiveThreshold = options.threshold ?? configuredThreshold ?? threshold;
    const coverage = mergeCoverage(before, after);
    const unavailable = missingEvidence(options, range, scan);
    const context = range.kind === "range" ? { scope: { base: range.base, head: range.head }, provenance } : undefined;
    const decision = (0,_evaluate_js__WEBPACK_IMPORTED_MODULE_4__/* .evaluateCiDecision */ .m)(unavailable ?? evidence, ciPolicy(mode, effectiveThreshold), effectiveThreshold, context);
    return {
        decision: {
            ...decision,
            event,
            coverage,
            provenance,
            policyDigest,
            severityThreshold: effectiveThreshold,
            ...(incremental ? { incremental } : {}),
        },
        ...(unavailable ? {} : { report }),
    };
}
async function runCiGate(options) {
    const { root, today = new Date().toISOString().slice(0, 10), threshold = "high", mode } = options;
    try {
        const policy = ciPolicy(mode, threshold);
        if (!(0,_velella_ebb_registry__WEBPACK_IMPORTED_MODULE_0__/* .isIsoDate */ .s6)(today))
            return failedCiGate(options, "invalid-evaluation-date");
        const range = resolveScope(root, options);
        const event = eventScope(options, range);
        if (range.kind !== "range" && range.kind !== "full") {
            return {
                decision: {
                    ...(0,_evaluate_js__WEBPACK_IMPORTED_MODULE_4__/* .evaluateCiDecision */ .m)({ unavailable: range.kind, reason: range.reason }, policy, threshold),
                    event,
                },
            };
        }
        return await evaluateRange(options, range, threshold, today, event);
    }
    catch (error) {
        const reason = mode === "protect" && threshold === "none" ? "invalid-protect-threshold" : "evaluation-failed";
        return failedCiGate(options, reason, error instanceof Error ? error.message : undefined);
    }
}
//# sourceMappingURL=index.js.map
__webpack_async_result__();
} catch(e) { __webpack_async_result__(e); } });

/***/ }),

/***/ 60300:
/***/ ((__webpack_module__, __webpack_exports__, __webpack_require__) => {

__webpack_require__.a(__webpack_module__, async (__webpack_handle_async_dependencies__, __webpack_async_result__) => { try {
/* harmony export */ __webpack_require__.d(__webpack_exports__, {
/* harmony export */   As: () => (/* binding */ ciLifecycleRules),
/* harmony export */   Ki: () => (/* binding */ baselineOptions),
/* harmony export */   Xj: () => (/* binding */ gateThreshold),
/* harmony export */   yQ: () => (/* binding */ ciHistoryDepth),
/* harmony export */   zB: () => (/* binding */ gateMode)
/* harmony export */ });
/* harmony import */ var _domain_js__WEBPACK_IMPORTED_MODULE_0__ = __webpack_require__(82793);
/* harmony import */ var _baseline_js__WEBPACK_IMPORTED_MODULE_1__ = __webpack_require__(60118);
/* harmony import */ var _policy_js__WEBPACK_IMPORTED_MODULE_2__ = __webpack_require__(11955);
var __webpack_async_dependencies__ = __webpack_handle_async_dependencies__([_baseline_js__WEBPACK_IMPORTED_MODULE_1__, _policy_js__WEBPACK_IMPORTED_MODULE_2__]);
([_baseline_js__WEBPACK_IMPORTED_MODULE_1__, _policy_js__WEBPACK_IMPORTED_MODULE_2__] = __webpack_async_dependencies__.then ? (await __webpack_async_dependencies__)() : __webpack_async_dependencies__);



function gateMode(input) {
    if (!input)
        return "protect";
    if (input === "observe" || input === "protect" || input === "enforce")
        return input;
    throw new Error("CI mode must be observe, protect or enforce.");
}
function gateThreshold(input) {
    if (!input || input === "none")
        return input === "none" ? input : undefined;
    const value = _domain_js__WEBPACK_IMPORTED_MODULE_0__/* .severityValues */ .Ss.find((severity) => severity === input);
    if (!value)
        throw new Error("Invalid CI severity threshold.");
    return value;
}
function numberOption(input, label, max) {
    if (!/^\d+$/.test(input) || Number(input) > max)
        throw new Error(`${label} must be a whole number from 0 to ${max}.`);
    return Number(input);
}
function baselineOptions(warn, expired) {
    const onExpired = _baseline_js__WEBPACK_IMPORTED_MODULE_1__/* .expiredPolicies */ .y0.find((policy) => policy === expired);
    if (expired && !onExpired)
        throw new Error("Expired baseline behavior must be resurface or fail.");
    const warnWithinDays = warn === undefined ? undefined : numberOption(warn, "Baseline warning days", 365);
    return { ...(onExpired ? { onExpired } : {}), ...(warnWithinDays === undefined ? {} : { warnWithinDays }) };
}
function ciHistoryDepth(depth) {
    return depth === undefined ? undefined : numberOption(depth, "History depth", 100);
}
function ciLifecycleRules(ended, within) {
    const days = within === undefined ? undefined : (0,_policy_js__WEBPACK_IMPORTED_MODULE_2__/* .parseFailWithin */ .F5)(within);
    if (within !== undefined && days === undefined)
        throw new Error("Fail-within must be a whole number of days from 0 to 3650.");
    return (0,_policy_js__WEBPACK_IMPORTED_MODULE_2__/* .lifecycleGateRules */ .rY)(ended, days);
}
//# sourceMappingURL=options.js.map
__webpack_async_result__();
} catch(e) { __webpack_async_result__(e); } });

/***/ }),

/***/ 58190:
/***/ ((__webpack_module__, __webpack_exports__, __webpack_require__) => {

__webpack_require__.a(__webpack_module__, async (__webpack_handle_async_dependencies__, __webpack_async_result__) => { try {
/* harmony export */ __webpack_require__.d(__webpack_exports__, {
/* harmony export */   k: () => (/* binding */ resolveCiRange)
/* harmony export */ });
/* harmony import */ var node_child_process__WEBPACK_IMPORTED_MODULE_0__ = __webpack_require__(31421);
/* harmony import */ var _diff_js__WEBPACK_IMPORTED_MODULE_1__ = __webpack_require__(82114);
var __webpack_async_dependencies__ = __webpack_handle_async_dependencies__([_diff_js__WEBPACK_IMPORTED_MODULE_1__]);
_diff_js__WEBPACK_IMPORTED_MODULE_1__ = (__webpack_async_dependencies__.then ? (await __webpack_async_dependencies__)() : __webpack_async_dependencies__)[0];


const objectId = /^(?:[0-9a-f]{40}|[0-9a-f]{64})$/i;
const zero = /^0+$/;
const maxDepth = 100;
function validSha(sha) {
    return objectId.test(sha) && !zero.test(sha);
}
function commitExists(root, sha) {
    try {
        return (0,_diff_js__WEBPACK_IMPORTED_MODULE_1__/* .git */ .$Y)(root, ["cat-file", "-t", sha]).toString().trim() === "commit";
    }
    catch (error) {
        if (error instanceof _diff_js__WEBPACK_IMPORTED_MODULE_1__/* .DiffError */ .a2)
            return false;
        throw error;
    }
}
function obtainCommit(root, sha, depth) {
    if (commitExists(root, sha))
        return true;
    if (depth === undefined)
        return false;
    (0,node_child_process__WEBPACK_IMPORTED_MODULE_0__.spawnSync)("git", [
        "-c",
        "core.hooksPath=" + (process.platform === "win32" ? "NUL" : "/dev/null"),
        "-c",
        "protocol.ext.allow=never",
        "fetch",
        "--no-tags",
        "--no-recurse-submodules",
        "--no-write-fetch-head",
        "--no-auto-maintenance",
        "--no-prune",
        "--depth",
        String(depth),
        "origin",
        sha,
    ], {
        cwd: root,
        timeout: 15_000,
        stdio: "ignore",
        env: { ...process.env, GIT_TERMINAL_PROMPT: "0", GIT_NO_LAZY_FETCH: "1" },
    });
    return commitExists(root, sha);
}
function pushState(root, event, base, head) {
    if (event.event !== "push")
        return null;
    if (event.forced !== undefined)
        return event.forced;
    try {
        (0,_diff_js__WEBPACK_IMPORTED_MODULE_1__/* .git */ .$Y)(root, ["merge-base", "--is-ancestor", base, head]);
        return false;
    }
    catch {
        return (0,_diff_js__WEBPACK_IMPORTED_MODULE_1__/* .git */ .$Y)(root, ["rev-parse", "--is-shallow-repository"]).toString().trim() === "false" ? true : null;
    }
}
function conflict(explicit, provided) {
    return explicit !== undefined && provided !== undefined && explicit.toLowerCase() !== provided.toLowerCase();
}
function invalidOptions(event, options) {
    const { base, head, fullScan, historyDepth } = options;
    if (historyDepth !== undefined && (!Number.isInteger(historyDepth) || historyDepth < 1 || historyDepth > maxDepth)) {
        return "invalid-history-depth";
    }
    if ([base, head].some((value) => value !== undefined && !validSha(value)))
        return "invalid-explicit-ref";
    if (fullScan && base !== undefined)
        return "full-scan-with-base";
    if (conflict(base, event.base) || conflict(head, event.head))
        return "conflicting-provider-ref";
    return undefined;
}
function headRef(root, event, options) {
    const head = options.head ?? event.head ?? (options.fullScan ? (0,_diff_js__WEBPACK_IMPORTED_MODULE_1__/* .git */ .$Y)(root, ["rev-parse", "HEAD"]).toString().trim() : "");
    return head;
}
function resolveCiRange(root, event, options) {
    const invalid = invalidOptions(event, options);
    if (invalid)
        return { kind: "error", reason: invalid };
    if (event.deleted || (event.head && zero.test(event.head)))
        return { kind: "inconclusive", reason: "deleted-ref" };
    const head = headRef(root, event, options);
    if (!head || !validSha(head))
        return { kind: "inconclusive", reason: "missing-or-invalid-head" };
    if (!obtainCommit(root, head, options.historyDepth))
        return { kind: "inconclusive", reason: "head-unavailable" };
    if (options.fullScan)
        return { kind: "full", head: head.toLowerCase() };
    const base = options.base ?? event.base;
    if (!base || !validSha(base))
        return { kind: "inconclusive", reason: "missing-or-invalid-base" };
    if (!obtainCommit(root, base, options.historyDepth))
        return { kind: "inconclusive", reason: "base-unavailable" };
    return {
        kind: "range",
        base: base.toLowerCase(),
        head: head.toLowerCase(),
        forcePush: pushState(root, event, base, head),
    };
}
//# sourceMappingURL=refs.js.map
__webpack_async_result__();
} catch(e) { __webpack_async_result__(e); } });

/***/ }),

/***/ 79748:
/***/ ((__webpack_module__, __webpack_exports__, __webpack_require__) => {

__webpack_require__.a(__webpack_module__, async (__webpack_handle_async_dependencies__, __webpack_async_result__) => { try {
/* harmony export */ __webpack_require__.d(__webpack_exports__, {
/* harmony export */   Jd: () => (/* binding */ renderCiSummary),
/* harmony export */   U6: () => (/* binding */ writeCiReport),
/* harmony export */   r_: () => (/* binding */ renderCiDecision)
/* harmony export */ });
/* unused harmony export writeCiCodeQuality */
/* harmony import */ var node_fs_promises__WEBPACK_IMPORTED_MODULE_0__ = __webpack_require__(51455);
/* harmony import */ var node_path__WEBPACK_IMPORTED_MODULE_1__ = __webpack_require__(76760);
/* harmony import */ var _reporters_js__WEBPACK_IMPORTED_MODULE_2__ = __webpack_require__(22027);
var __webpack_async_dependencies__ = __webpack_handle_async_dependencies__([_reporters_js__WEBPACK_IMPORTED_MODULE_2__]);
_reporters_js__WEBPACK_IMPORTED_MODULE_2__ = (__webpack_async_dependencies__.then ? (await __webpack_async_dependencies__)() : __webpack_async_dependencies__)[0];



const guidance = {
    "base-unavailable": "Ensure the base commit is available in the checkout, or opt in to bounded history fetching.",
    "head-unavailable": "Check out the event head, or opt in to bounded history fetching.",
    "missing-or-invalid-base": "Provide the full base commit SHA for the comparison.",
    "missing-or-invalid-head": "Provide the full head commit SHA for the comparison.",
    "protect-requires-base": "Use a commit pair to evaluate Protect.",
};
function renderCiSummary(decision) {
    const { introduced, existing, resolved } = decision.findings;
    const event = decision.event;
    const detail = guidance[decision.reason];
    return [
        "## Offing CI decision",
        "",
        `**${decision.status}** · ${decision.reason} · ${decision.policy.mode} · exit ${decision.exitCode}`,
        ...(detail ? ["", detail] : []),
        ...(event ? ["", `Scope: ${event.provider} / ${event.event} / ${event.comparison}.`] : []),
        "",
        `${introduced.length} introduced, ${existing.length} existing, ${resolved.length} resolved.`,
        "",
    ].join("\n");
}
function renderCiDecision(decision) {
    return JSON.stringify(decision, null, 2) + "\n";
}
async function writeCiReport(path, content) {
    const target = (0,node_path__WEBPACK_IMPORTED_MODULE_1__.resolve)(path);
    await (0,node_fs_promises__WEBPACK_IMPORTED_MODULE_0__.mkdir)((0,node_path__WEBPACK_IMPORTED_MODULE_1__.dirname)(target), { recursive: true });
    await (0,node_fs_promises__WEBPACK_IMPORTED_MODULE_0__.writeFile)(target, content, "utf8");
    return target;
}
async function writeCiCodeQuality(path, result) {
    if (result.report)
        await writeCiReport(path, renderCodeQuality(result.report) + "\n");
}
//# sourceMappingURL=render.js.map
__webpack_async_result__();
} catch(e) { __webpack_async_result__(e); } });

/***/ }),

/***/ 621:
/***/ ((__webpack_module__, __webpack_exports__, __webpack_require__) => {

__webpack_require__.a(__webpack_module__, async (__webpack_handle_async_dependencies__, __webpack_async_result__) => { try {
/* harmony export */ __webpack_require__.d(__webpack_exports__, {
/* harmony export */   F: () => (/* binding */ scanCiRange)
/* harmony export */ });
/* harmony import */ var node_fs_promises__WEBPACK_IMPORTED_MODULE_0__ = __webpack_require__(51455);
/* harmony import */ var node_os__WEBPACK_IMPORTED_MODULE_1__ = __webpack_require__(48161);
/* harmony import */ var node_path__WEBPACK_IMPORTED_MODULE_2__ = __webpack_require__(76760);
/* harmony import */ var _baseline_js__WEBPACK_IMPORTED_MODULE_3__ = __webpack_require__(60118);
/* harmony import */ var node_crypto__WEBPACK_IMPORTED_MODULE_4__ = __webpack_require__(77598);
/* harmony import */ var _config_js__WEBPACK_IMPORTED_MODULE_5__ = __webpack_require__(19275);
/* harmony import */ var _detectors_index_js__WEBPACK_IMPORTED_MODULE_6__ = __webpack_require__(76037);
/* harmony import */ var _diff_js__WEBPACK_IMPORTED_MODULE_7__ = __webpack_require__(82114);
/* harmony import */ var _ebb_data_js__WEBPACK_IMPORTED_MODULE_8__ = __webpack_require__(99879);
/* harmony import */ var _engine_index_js__WEBPACK_IMPORTED_MODULE_9__ = __webpack_require__(4720);
/* harmony import */ var _fleet_policy_load_js__WEBPACK_IMPORTED_MODULE_10__ = __webpack_require__(25287);
/* harmony import */ var _version_js__WEBPACK_IMPORTED_MODULE_14__ = __webpack_require__(9161);
/* harmony import */ var _evidence_js__WEBPACK_IMPORTED_MODULE_11__ = __webpack_require__(13529);
/* harmony import */ var _snapshot_js__WEBPACK_IMPORTED_MODULE_12__ = __webpack_require__(52832);
/* harmony import */ var _ci_incremental_review_adapter_js__WEBPACK_IMPORTED_MODULE_13__ = __webpack_require__(43885);
var __webpack_async_dependencies__ = __webpack_handle_async_dependencies__([_baseline_js__WEBPACK_IMPORTED_MODULE_3__, _config_js__WEBPACK_IMPORTED_MODULE_5__, _detectors_index_js__WEBPACK_IMPORTED_MODULE_6__, _diff_js__WEBPACK_IMPORTED_MODULE_7__, _ebb_data_js__WEBPACK_IMPORTED_MODULE_8__, _engine_index_js__WEBPACK_IMPORTED_MODULE_9__, _fleet_policy_load_js__WEBPACK_IMPORTED_MODULE_10__, _evidence_js__WEBPACK_IMPORTED_MODULE_11__, _snapshot_js__WEBPACK_IMPORTED_MODULE_12__, _ci_incremental_review_adapter_js__WEBPACK_IMPORTED_MODULE_13__]);
([_baseline_js__WEBPACK_IMPORTED_MODULE_3__, _config_js__WEBPACK_IMPORTED_MODULE_5__, _detectors_index_js__WEBPACK_IMPORTED_MODULE_6__, _diff_js__WEBPACK_IMPORTED_MODULE_7__, _ebb_data_js__WEBPACK_IMPORTED_MODULE_8__, _engine_index_js__WEBPACK_IMPORTED_MODULE_9__, _fleet_policy_load_js__WEBPACK_IMPORTED_MODULE_10__, _evidence_js__WEBPACK_IMPORTED_MODULE_11__, _snapshot_js__WEBPACK_IMPORTED_MODULE_12__, _ci_incremental_review_adapter_js__WEBPACK_IMPORTED_MODULE_13__] = __webpack_async_dependencies__.then ? (await __webpack_async_dependencies__)() : __webpack_async_dependencies__);















async function repositoryFile(root, path) {
    const cleanRoot = await (0,node_fs_promises__WEBPACK_IMPORTED_MODULE_0__.realpath)(root);
    const file = await (0,node_fs_promises__WEBPACK_IMPORTED_MODULE_0__.realpath)((0,node_path__WEBPACK_IMPORTED_MODULE_2__.resolve)(root, path));
    const inside = (0,node_path__WEBPACK_IMPORTED_MODULE_2__.relative)(cleanRoot, file);
    if (!inside || inside === ".." || inside.startsWith(".." + node_path__WEBPACK_IMPORTED_MODULE_2__.sep) || (0,node_path__WEBPACK_IMPORTED_MODULE_2__.isAbsolute)(inside)) {
        throw new Error("CI configuration files must stay within the scanned commit.");
    }
    return file;
}
function digestOf(inputs) {
    return (0,node_crypto__WEBPACK_IMPORTED_MODULE_4__.createHash)("sha256").update(JSON.stringify(inputs)).digest("hex");
}
async function snapshotConfig(head) {
    const file = (0,node_path__WEBPACK_IMPORTED_MODULE_2__.join)(head, _config_js__WEBPACK_IMPORTED_MODULE_5__/* .CONFIG_FILE_NAME */ .au);
    const info = await (0,node_fs_promises__WEBPACK_IMPORTED_MODULE_0__.lstat)(file).catch((error) => {
        if (error.code === "ENOENT")
            return undefined;
        throw error;
    });
    if (!info)
        return undefined;
    if (!info.isFile())
        throw new Error("CI configuration must be a regular file.");
    return (0,_config_js__WEBPACK_IMPORTED_MODULE_5__/* .loadConfig */ .Z9)(file);
}
async function snapshotInputs(root, head, options) {
    const config = await snapshotConfig(head);
    const dataVersion = options.dataVersion ?? config?.dataVersion;
    if (dataVersion)
        (0,_ebb_data_js__WEBPACK_IMPORTED_MODULE_8__/* .configureActiveData */ .FO)({ pinnedVersion: dataVersion });
    const baselinePaths = options.baseline ?? config?.baseline ?? [];
    const [active, policy, baseline] = await Promise.all([
        (0,_ebb_data_js__WEBPACK_IMPORTED_MODULE_8__/* .getActiveData */ .Z0)(),
        (0,_fleet_policy_load_js__WEBPACK_IMPORTED_MODULE_10__/* .resolveLifecyclePolicy */ .Z)({ root: head, today: options.today, config, repository: (0,node_path__WEBPACK_IMPORTED_MODULE_2__.basename)(root) }),
        baselinePaths.length
            ? Promise.all(baselinePaths.map((path) => repositoryFile(head, path))).then(_baseline_js__WEBPACK_IMPORTED_MODULE_3__/* .readBaselines */ .bm)
            : undefined,
    ]);
    return { active, config, policy, baseline };
}
/** What an incremental run exports; `partial` is absent when the whole tree has to be scanned. */
function exportHead(repository, range, directory, options) {
    const planned = options.incremental && range.kind === "range"
        ? (0,_ci_incremental_review_adapter_js__WEBPACK_IMPORTED_MODULE_13__/* .planIncrementalRange */ .P)(repository, range.base, range.head)
        : undefined;
    const partial = planned?.plan.mode === "incremental" ? planned : undefined;
    (0,_diff_js__WEBPACK_IMPORTED_MODULE_7__/* .exportRef */ .WM)(repository, range.head, directory, partial && [...partial.head, ...(options.baseline ?? [])]);
    return { plan: planned?.plan, partial };
}
async function scanCiRange(root, range, options) {
    const directory = await (0,node_fs_promises__WEBPACK_IMPORTED_MODULE_0__.mkdtemp)((0,node_path__WEBPACK_IMPORTED_MODULE_2__.join)((0,node_os__WEBPACK_IMPORTED_MODULE_1__.tmpdir)(), "offing-ci-"));
    try {
        const repository = await (0,_snapshot_js__WEBPACK_IMPORTED_MODULE_12__/* .ciSnapshotRepository */ .f)(root, directory);
        const head = await (0,node_fs_promises__WEBPACK_IMPORTED_MODULE_0__.mkdtemp)((0,node_path__WEBPACK_IMPORTED_MODULE_2__.join)(directory, "head-"));
        const { plan, partial } = exportHead(repository, range, head, options);
        const { active, config, policy, baseline } = await snapshotInputs(root, head, options);
        const provenance = {
            evaluatedAt: options.today + "T00:00:00.000Z",
            engineVersion: _version_js__WEBPACK_IMPORTED_MODULE_14__/* .VERSION */ .x,
            ebbDataVersion: active.info.version,
        };
        const scan = (snapshot) => (0,_engine_index_js__WEBPACK_IMPORTED_MODULE_9__/* .scanRepository */ .Gw)(snapshot, _detectors_index_js__WEBPACK_IMPORTED_MODULE_6__/* .builtInDetectors */ .j, {
            scannedAt: provenance.evaluatedAt,
            dataVersion: provenance.ebbDataVersion,
            noCache: true,
            repositorySettings: config ?? {},
        });
        const { before, after } = await scanPair({ directory, repository, head, range, scan, paths: partial?.base });
        const evaluated = await (0,_evidence_js__WEBPACK_IMPORTED_MODULE_11__/* .evaluateCiEvidence */ .x)(before, after, {
            config,
            policy,
            baseline,
            today: options.today,
            baselineOptions: options.baselineOptions,
            rules: options.rules,
            enforceIntroducedRules: true,
        });
        const policyDigest = digestOf([policy, options.rules, baseline, options.baselineOptions, config?.ignore]);
        return {
            ...evaluated,
            before,
            after,
            provenance,
            policyDigest,
            configuredThreshold: config?.failOn,
            plan,
        };
    }
    finally {
        await (0,node_fs_promises__WEBPACK_IMPORTED_MODULE_0__.rm)(directory, { recursive: true, force: true });
    }
}
/** A full scan has no base, so it compares against an empty one. */
async function scanPair({ directory, repository, head, range, scan, paths }) {
    const after = await scan(head);
    if (range.kind !== "range") {
        const { schemaVersion, scannedAt } = after;
        return { before: { schemaVersion, root: head, scannedAt, findings: [], diagnostics: [] }, after };
    }
    const snapshot = await (0,node_fs_promises__WEBPACK_IMPORTED_MODULE_0__.mkdtemp)((0,node_path__WEBPACK_IMPORTED_MODULE_2__.join)(directory, "base-"));
    (0,_diff_js__WEBPACK_IMPORTED_MODULE_7__/* .exportRef */ .WM)(repository, range.base, snapshot, paths);
    return { before: await scan(snapshot), after };
}
//# sourceMappingURL=scan.js.map
__webpack_async_result__();
} catch(e) { __webpack_async_result__(e); } });

/***/ }),

/***/ 52832:
/***/ ((__webpack_module__, __webpack_exports__, __webpack_require__) => {

__webpack_require__.a(__webpack_module__, async (__webpack_handle_async_dependencies__, __webpack_async_result__) => { try {
/* harmony export */ __webpack_require__.d(__webpack_exports__, {
/* harmony export */   f: () => (/* binding */ ciSnapshotRepository)
/* harmony export */ });
/* harmony import */ var node_fs_promises__WEBPACK_IMPORTED_MODULE_0__ = __webpack_require__(51455);
/* harmony import */ var node_path__WEBPACK_IMPORTED_MODULE_1__ = __webpack_require__(76760);
/* harmony import */ var _diff_js__WEBPACK_IMPORTED_MODULE_2__ = __webpack_require__(82114);
var __webpack_async_dependencies__ = __webpack_handle_async_dependencies__([_diff_js__WEBPACK_IMPORTED_MODULE_2__]);
_diff_js__WEBPACK_IMPORTED_MODULE_2__ = (__webpack_async_dependencies__.then ? (await __webpack_async_dependencies__)() : __webpack_async_dependencies__)[0];



async function ciSnapshotRepository(root, directory) {
    const format = (0,_diff_js__WEBPACK_IMPORTED_MODULE_2__/* .git */ .$Y)(root, ["rev-parse", "--show-object-format"]).toString().trim();
    const objects = (0,_diff_js__WEBPACK_IMPORTED_MODULE_2__/* .git */ .$Y)(root, ["rev-parse", "--path-format=absolute", "--git-path", "objects"]).toString().trimEnd();
    const repository = (0,node_path__WEBPACK_IMPORTED_MODULE_1__.join)(directory, "objects.git");
    (0,_diff_js__WEBPACK_IMPORTED_MODULE_2__/* .git */ .$Y)(directory, ["init", "--bare", "--template=", "--object-format=" + format, repository]);
    const info = (0,node_path__WEBPACK_IMPORTED_MODULE_1__.join)(repository, "info");
    const objectInfo = (0,node_path__WEBPACK_IMPORTED_MODULE_1__.join)(repository, "objects", "info");
    await Promise.all([(0,node_fs_promises__WEBPACK_IMPORTED_MODULE_0__.mkdir)(info, { recursive: true }), (0,node_fs_promises__WEBPACK_IMPORTED_MODULE_0__.mkdir)(objectInfo, { recursive: true })]);
    await Promise.all([
        (0,node_fs_promises__WEBPACK_IMPORTED_MODULE_0__.writeFile)((0,node_path__WEBPACK_IMPORTED_MODULE_1__.join)(objectInfo, "alternates"), objects + "\n"),
        // Use the committed bytes even when the project customizes its distribution archives.
        (0,node_fs_promises__WEBPACK_IMPORTED_MODULE_0__.writeFile)((0,node_path__WEBPACK_IMPORTED_MODULE_1__.join)(info, "attributes"), "* -export-ignore -export-subst\n"),
    ]);
    return repository;
}
//# sourceMappingURL=snapshot.js.map
__webpack_async_result__();
} catch(e) { __webpack_async_result__(e); } });

/***/ }),

/***/ 43885:
/***/ ((__webpack_module__, __webpack_exports__, __webpack_require__) => {

__webpack_require__.a(__webpack_module__, async (__webpack_handle_async_dependencies__, __webpack_async_result__) => { try {
/* harmony export */ __webpack_require__.d(__webpack_exports__, {
/* harmony export */   P: () => (/* binding */ planIncrementalRange)
/* harmony export */ });
/* harmony import */ var _diff_js__WEBPACK_IMPORTED_MODULE_0__ = __webpack_require__(82114);
/* harmony import */ var _affected_js__WEBPACK_IMPORTED_MODULE_1__ = __webpack_require__(66264);
var __webpack_async_dependencies__ = __webpack_handle_async_dependencies__([_diff_js__WEBPACK_IMPORTED_MODULE_0__, _affected_js__WEBPACK_IMPORTED_MODULE_1__]);
([_diff_js__WEBPACK_IMPORTED_MODULE_0__, _affected_js__WEBPACK_IMPORTED_MODULE_1__] = __webpack_async_dependencies__.then ? (await __webpack_async_dependencies__)() : __webpack_async_dependencies__);


const metadata = /\.ya?ml$/i;
function fields(output) {
    return output.toString().split("\0").filter(Boolean);
}
function entries(repository, ref) {
    return fields((0,_diff_js__WEBPACK_IMPORTED_MODULE_0__/* .git */ .$Y)(repository, ["ls-tree", "-r", "-z", "--full-tree", ref])).map((entry) => {
        const [info = "", path = ""] = entry.split("\t");
        const [mode = "", , object = ""] = info.split(" ");
        return { path, mode, object };
    });
}
/** Many blobs from one `git` process, in the order asked: each is `<id> blob <size>`, the bytes and a newline. */
function blobs(repository, objects) {
    if (!objects.length)
        return [];
    const output = (0,_diff_js__WEBPACK_IMPORTED_MODULE_0__/* .git */ .$Y)(repository, ["cat-file", "--batch"], Buffer.from(objects.join("\n") + "\n"));
    let at = 0;
    return objects.map(() => {
        const start = output.indexOf("\n", at) + 1;
        const size = Number(output.subarray(at, start).toString().trim().split(" ")[2]);
        at = start + size + 1;
        return output.subarray(start, start + size).toString();
    });
}
/** Every path of one commit, with the text of the YAML files that carry references when `read` asks for it. */
function tree(repository, listed, read) {
    const wanted = read
        ? listed.filter(({ path, mode }) => (0,_affected_js__WEBPACK_IMPORTED_MODULE_1__/* .graphFile */ .z7)(path) && metadata.test(path) && mode !== "120000")
        : [];
    const contents = blobs(repository, wanted.map(({ object }) => object));
    const found = new Map(listed.map(({ path }) => [path, undefined]));
    wanted.forEach(({ path }, index) => found.set(path, contents[index]));
    return found;
}
function planIncrementalRange(repository, base, head) {
    const changed = fields((0,_diff_js__WEBPACK_IMPORTED_MODULE_0__/* .git */ .$Y)(repository, ["diff", "--name-only", "--no-renames", "-z", base, head, "--"]));
    const listed = [entries(repository, base), entries(repository, head)];
    // A change outside the graph is a full evaluation whatever the files say, so they are not read.
    const read = changed.every(_affected_js__WEBPACK_IMPORTED_MODULE_1__/* .graphFile */ .z7);
    const before = tree(repository, listed[0], read);
    const after = tree(repository, listed[1], read);
    const links = new Set(listed.flat().flatMap(({ path, mode }) => (mode === "120000" ? [path] : [])));
    let plan = (0,_affected_js__WEBPACK_IMPORTED_MODULE_1__/* .planAffected */ .kw)({ changed, base: before, head: after });
    if (plan.mode === "incremental" && plan.files.some((path) => links.has(path))) {
        plan = { mode: "full", reasons: ["symbolic-link"] };
    }
    const files = plan.mode === "incremental" ? plan.files : [];
    return { plan, base: files.filter((path) => before.has(path)), head: files.filter((path) => after.has(path)) };
}
//# sourceMappingURL=adapter.js.map
__webpack_async_result__();
} catch(e) { __webpack_async_result__(e); } });

/***/ }),

/***/ 66264:
/***/ ((__webpack_module__, __webpack_exports__, __webpack_require__) => {

__webpack_require__.a(__webpack_module__, async (__webpack_handle_async_dependencies__, __webpack_async_result__) => { try {
/* harmony export */ __webpack_require__.d(__webpack_exports__, {
/* harmony export */   O0: () => (/* binding */ decisionScopeKey),
/* harmony export */   kw: () => (/* binding */ planAffected),
/* harmony export */   z7: () => (/* binding */ graphFile)
/* harmony export */ });
/* harmony import */ var node_crypto__WEBPACK_IMPORTED_MODULE_0__ = __webpack_require__(77598);
/* harmony import */ var node_path__WEBPACK_IMPORTED_MODULE_1__ = __webpack_require__(76760);
/* harmony import */ var yaml__WEBPACK_IMPORTED_MODULE_2__ = __webpack_require__(38815);
/* harmony import */ var _config_js__WEBPACK_IMPORTED_MODULE_3__ = __webpack_require__(19275);
/* harmony import */ var _actions_lockfile_reader_js__WEBPACK_IMPORTED_MODULE_4__ = __webpack_require__(43098);
/* harmony import */ var _github_api_values_js__WEBPACK_IMPORTED_MODULE_5__ = __webpack_require__(88130);
var __webpack_async_dependencies__ = __webpack_handle_async_dependencies__([_config_js__WEBPACK_IMPORTED_MODULE_3__]);
_config_js__WEBPACK_IMPORTED_MODULE_3__ = (__webpack_async_dependencies__.then ? (await __webpack_async_dependencies__)() : __webpack_async_dependencies__)[0];






const workflowFile = /^\.github\/workflows\/[^/]+\.ya?ml$/i;
const actionFile = /(?:^|\/)action\.ya?ml$/i;
/** Files that only state a runtime version; a manifest named as a version file changes more than the job. */
const versionFile = /(?:^|\/)(?:\.nvmrc|\.node-version|\.python-version|\.ruby-version|\.java-version|\.tool-versions)$/;
function graphFile(path) {
    return workflowFile.test(path) || actionFile.test(path) || versionFile.test(path) || path === _actions_lockfile_reader_js__WEBPACK_IMPORTED_MODULE_4__/* .lockfilePath */ .VV;
}
const mapping = (value) => (0,_github_api_values_js__WEBPACK_IMPORTED_MODULE_5__/* .record */ .g1)(value) ?? {};
function list(value) {
    return Array.isArray(value) ? value : [];
}
class Unknown extends Error {
}
function localTarget(uses, paths) {
    const path = node_path__WEBPACK_IMPORTED_MODULE_1__.posix.normalize(uses).replace(/\/$/, "");
    const target = [path, node_path__WEBPACK_IMPORTED_MODULE_1__.posix.join(path, "action.yml"), node_path__WEBPACK_IMPORTED_MODULE_1__.posix.join(path, "action.yaml")].find((candidate) => graphFile(candidate) && paths.has(candidate));
    if (!target)
        throw new Unknown("unresolved-local-reference");
    return target;
}
function usesTarget(uses, paths) {
    if (typeof uses !== "string")
        return undefined;
    if (uses.includes("${{"))
        throw new Unknown("expression-reference");
    return uses.startsWith("./") ? localTarget(uses, paths) : undefined;
}
function inputTargets(inputs, paths) {
    return Object.entries(mapping(inputs))
        .filter(([name]) => name.endsWith("-version-file"))
        .map(([, value]) => {
        if (typeof value !== "string" || value.includes("${{"))
            throw new Unknown("expression-reference");
        const path = node_path__WEBPACK_IMPORTED_MODULE_1__.posix.normalize(value);
        if (!versionFile.test(path) || !paths.has(path))
            throw new Unknown("unsupported-version-file");
        return path;
    });
}
function stepEdges(job, steps, paths) {
    return list(steps).flatMap((step) => {
        const { uses, with: inputs } = mapping(step);
        const called = usesTarget(uses, paths);
        return [...(called ? [called] : []), ...inputTargets(inputs, paths)].map((to) => ({ job, to }));
    });
}
function fileEdges(contents, paths) {
    const document = (0,yaml__WEBPACK_IMPORTED_MODULE_2__/* .parseDocument */ .Tp)(contents);
    if (document.errors.length)
        throw new Unknown("unreadable-workflow");
    const { jobs, runs } = mapping(document.toJS());
    const inJobs = Object.entries(mapping(jobs)).flatMap(([job, value]) => {
        const { uses, steps } = mapping(value);
        const called = usesTarget(uses, paths);
        return [{ job, to: called ?? "" }, ...stepEdges(job, steps, paths)];
    });
    return [...inJobs, ...stepEdges("", mapping(runs)["steps"], paths)];
}
/** The references of both commits together, so a removed dependency still leads back to its caller. */
function references({ base, head }) {
    const paths = new Set([...base.keys(), ...head.keys()]);
    const edges = new Map();
    for (const [path, contents] of [...base, ...head]) {
        if (contents === undefined)
            continue;
        edges.set(path, [...(edges.get(path) ?? []), ...fileEdges(contents, paths)]);
    }
    return edges;
}
/** Grows `found` along `next` until nothing new is reached. */
function closure(found, next) {
    for (const path of found)
        for (const linked of next(path))
            found.add(linked);
    return found;
}
function incremental(input) {
    const edges = references(input);
    const paths = new Set([...input.base.keys(), ...input.head.keys()]);
    const changed = new Set(input.changed);
    // The lockfile scopes every workflow's dependencies, so a change to it reaches all of them.
    const relocked = changed.has(_actions_lockfile_reader_js__WEBPACK_IMPORTED_MODULE_4__/* .lockfilePath */ .VV);
    if (relocked)
        for (const path of paths)
            if (workflowFile.test(path))
                changed.add(path);
    const affected = closure(changed, (path) => [...edges].filter(([, out]) => out.some(({ to }) => to === path)).map(([from]) => from));
    const jobs = new Map();
    for (const workflow of [...affected].filter((path) => workflowFile.test(path)).sort()) {
        const whole = input.changed.includes(workflow) || relocked;
        for (const { job, to } of edges.get(workflow) ?? []) {
            if (whole || affected.has(to))
                jobs.set(JSON.stringify([workflow, job]), { workflow, job });
        }
    }
    const files = closure(new Set(affected), (path) => (edges.get(path) ?? []).flatMap(({ to }) => (to ? [to] : [])));
    if (files.size && paths.has(_actions_lockfile_reader_js__WEBPACK_IMPORTED_MODULE_4__/* .lockfilePath */ .VV))
        files.add(_actions_lockfile_reader_js__WEBPACK_IMPORTED_MODULE_4__/* .lockfilePath */ .VV);
    return { mode: "incremental", files: [...files].sort(), jobs: [...jobs.values()] };
}
/** What a change can reach. Anything the Actions graph cannot account for asks for a full evaluation. */
function planAffected(input) {
    const reasons = new Set();
    if (input.base.has(_config_js__WEBPACK_IMPORTED_MODULE_3__/* .CONFIG_FILE_NAME */ .au) || input.head.has(_config_js__WEBPACK_IMPORTED_MODULE_3__/* .CONFIG_FILE_NAME */ .au)) {
        // shortcut: any repository config means full evaluation, since it may name policy and baseline files; resolve
        // those inputs into the plan if configured repositories need incremental review.
        reasons.add("repository-config");
    }
    if (input.changed.some((path) => !graphFile(path)))
        reasons.add("outside-actions-graph");
    if (reasons.size)
        return { mode: "full", reasons: [...reasons].sort() };
    try {
        return incremental(input);
    }
    catch (error) {
        if (error instanceof Unknown)
            return { mode: "full", reasons: [error.message] };
        throw error;
    }
}
/** Scope of a reusable decision: any change of content, contract, Offing, Ebb data or policy gives a new key. */
function decisionScopeKey(scope) {
    return (0,node_crypto__WEBPACK_IMPORTED_MODULE_0__.createHash)("sha256")
        .update(JSON.stringify([scope.content, scope.contract, scope.offingVersion, scope.ebbDataVersion, scope.policyDigest]))
        .digest("hex");
}
//# sourceMappingURL=affected.js.map
__webpack_async_result__();
} catch(e) { __webpack_async_result__(e); } });

/***/ }),

/***/ 97966:
/***/ ((__webpack_module__, __webpack_exports__, __webpack_require__) => {

__webpack_require__.a(__webpack_module__, async (__webpack_handle_async_dependencies__, __webpack_async_result__) => { try {
/* harmony export */ __webpack_require__.d(__webpack_exports__, {
/* harmony export */   V: () => (/* binding */ fetchCiRefs)
/* harmony export */ });
/* harmony import */ var _ci_gate_refs_js__WEBPACK_IMPORTED_MODULE_0__ = __webpack_require__(58190);
var __webpack_async_dependencies__ = __webpack_handle_async_dependencies__([_ci_gate_refs_js__WEBPACK_IMPORTED_MODULE_0__]);
_ci_gate_refs_js__WEBPACK_IMPORTED_MODULE_0__ = (__webpack_async_dependencies__.then ? (await __webpack_async_dependencies__)() : __webpack_async_dependencies__)[0];

const maxAttempts = 3;
const defaultAttempts = 2;
const defaultBudgetMs = 60_000;
function missingCommit(range) {
    if (range.kind !== "inconclusive")
        return undefined;
    if (range.reason === "base-unavailable")
        return "base";
    return range.reason === "head-unavailable" ? "head" : undefined;
}
/**
 * The network half of an incremental review, apart from the offline scan. It fetches only the exact commits the
 * event names, and only when `historyDepth` asks for it; it never unshallows. A commit still absent after the
 * attempt and time budget is reported as missing.
 */
function fetchCiRefs(root, event, options, now = Date.now) {
    const deadline = now() + (options.budgetMs ?? defaultBudgetMs);
    const limit = options.historyDepth === undefined ? 1 : Math.min(Math.max(options.attempts ?? defaultAttempts, 1), maxAttempts);
    let range = (0,_ci_gate_refs_js__WEBPACK_IMPORTED_MODULE_0__/* .resolveCiRange */ .k)(root, event, options);
    let attempts = 1;
    while (attempts < limit && missingCommit(range) && now() < deadline) {
        range = (0,_ci_gate_refs_js__WEBPACK_IMPORTED_MODULE_0__/* .resolveCiRange */ .k)(root, event, options);
        attempts++;
    }
    const missing = missingCommit(range);
    return { range, attempts, ...(missing ? { missing } : {}) };
}
//# sourceMappingURL=refs.js.map
__webpack_async_result__();
} catch(e) { __webpack_async_result__(e); } });

/***/ }),

/***/ 90664:
/***/ ((__webpack_module__, __webpack_exports__, __webpack_require__) => {

__webpack_require__.a(__webpack_module__, async (__webpack_handle_async_dependencies__, __webpack_async_result__) => { try {
/* harmony export */ __webpack_require__.d(__webpack_exports__, {
/* harmony export */   runGitHubCiGate: () => (/* binding */ runGitHubCiGate)
/* harmony export */ });
/* harmony import */ var node_fs_promises__WEBPACK_IMPORTED_MODULE_0__ = __webpack_require__(51455);
/* harmony import */ var node_path__WEBPACK_IMPORTED_MODULE_1__ = __webpack_require__(76760);
/* harmony import */ var _action_io_js__WEBPACK_IMPORTED_MODULE_2__ = __webpack_require__(99076);
/* harmony import */ var _ci_gate_github_js__WEBPACK_IMPORTED_MODULE_6__ = __webpack_require__(83503);
/* harmony import */ var _ci_gate_index_js__WEBPACK_IMPORTED_MODULE_3__ = __webpack_require__(92290);
/* harmony import */ var _ci_gate_options_js__WEBPACK_IMPORTED_MODULE_4__ = __webpack_require__(60300);
/* harmony import */ var _ci_gate_render_js__WEBPACK_IMPORTED_MODULE_5__ = __webpack_require__(79748);
var __webpack_async_dependencies__ = __webpack_handle_async_dependencies__([_ci_gate_index_js__WEBPACK_IMPORTED_MODULE_3__, _ci_gate_options_js__WEBPACK_IMPORTED_MODULE_4__, _ci_gate_render_js__WEBPACK_IMPORTED_MODULE_5__]);
([_ci_gate_index_js__WEBPACK_IMPORTED_MODULE_3__, _ci_gate_options_js__WEBPACK_IMPORTED_MODULE_4__, _ci_gate_render_js__WEBPACK_IMPORTED_MODULE_5__] = __webpack_async_dependencies__.then ? (await __webpack_async_dependencies__)() : __webpack_async_dependencies__);







async function decide(input, env, event) {
    try {
        if ([env.INPUT_SBOM, env.INPUT_IMAGE, env.INPUT_PATHS, env["INPUT_RELEASE-GATE-DAYS"]].some((value) => value?.trim())) {
            return (0,_ci_gate_index_js__WEBPACK_IMPORTED_MODULE_3__/* .failedCiGate */ .Lo)(input, "incompatible-action-input");
        }
        return await (0,_ci_gate_index_js__WEBPACK_IMPORTED_MODULE_3__/* .runCiGate */ .dS)({
            ...input,
            event: (0,_ci_gate_github_js__WEBPACK_IMPORTED_MODULE_6__/* .githubRefs */ .w)(env.GITHUB_EVENT_NAME, event),
            mode: (0,_ci_gate_options_js__WEBPACK_IMPORTED_MODULE_4__/* .gateMode */ .zB)(env["INPUT_CI-MODE"]),
            threshold: (0,_ci_gate_options_js__WEBPACK_IMPORTED_MODULE_4__/* .gateThreshold */ .Xj)(env["INPUT_FAIL-ON-SEVERITY"]),
            fullScan: env["INPUT_CI-FULL"] === "true",
            historyDepth: (0,_ci_gate_options_js__WEBPACK_IMPORTED_MODULE_4__/* .ciHistoryDepth */ .yQ)(env["INPUT_CI-FETCH-DEPTH"] || undefined),
            dataVersion: env.OFFING_DATA_VERSION,
            today: env.INPUT_TODAY,
            baseline: env.INPUT_BASELINE ? [env.INPUT_BASELINE] : undefined,
            baselineOptions: (0,_ci_gate_options_js__WEBPACK_IMPORTED_MODULE_4__/* .baselineOptions */ .Ki)(env["INPUT_BASELINE-WARN-DAYS"], env["INPUT_ON-EXPIRED"]),
            rules: (0,_ci_gate_options_js__WEBPACK_IMPORTED_MODULE_4__/* .ciLifecycleRules */ .As)(env["INPUT_FAIL-ON-EOL"] === "true", env["INPUT_FAIL-WITHIN"] || undefined),
        });
    }
    catch (error) {
        return (0,_ci_gate_index_js__WEBPACK_IMPORTED_MODULE_3__/* .failedCiGate */ .Lo)(input, "invalid-action-input", error instanceof Error ? error.message : undefined);
    }
}
async function runGitHubCiGate(env) {
    const workspace = env.GITHUB_WORKSPACE ?? process.cwd();
    const root = (0,node_path__WEBPACK_IMPORTED_MODULE_1__.resolve)(workspace, env.INPUT_PATH || ".");
    const event = { provider: "github", event: "unsupported", base: undefined, head: undefined };
    const input = { root, event, mode: "protect" };
    let payload;
    let result;
    try {
        payload = env.GITHUB_EVENT_PATH ? JSON.parse(await (0,node_fs_promises__WEBPACK_IMPORTED_MODULE_0__.readFile)(env.GITHUB_EVENT_PATH, "utf8")) : undefined;
        result = await decide(input, env, payload);
    }
    catch (error) {
        result = (0,_ci_gate_index_js__WEBPACK_IMPORTED_MODULE_3__/* .failedCiGate */ .Lo)(input, "invalid-action-input", error instanceof Error ? error.message : undefined);
    }
    const report = await (0,_ci_gate_render_js__WEBPACK_IMPORTED_MODULE_5__/* .writeCiReport */ .U6)((0,node_path__WEBPACK_IMPORTED_MODULE_1__.resolve)(env.RUNNER_TEMP ?? workspace, "offing-ci-decision.json"), (0,_ci_gate_render_js__WEBPACK_IMPORTED_MODULE_5__/* .renderCiDecision */ .r_)(result.decision));
    await (0,_action_io_js__WEBPACK_IMPORTED_MODULE_2__/* .setOutput */ .u)("ci-decision-path", report);
    await (0,_action_io_js__WEBPACK_IMPORTED_MODULE_2__/* .writeSummary */ .S)((0,_ci_gate_render_js__WEBPACK_IMPORTED_MODULE_5__/* .renderCiSummary */ .Jd)(result.decision));
    if (env["INPUT_UPGRADE-REVIEW"] === "true") {
        const { companionActionSummary } = await __webpack_require__.e(/* import() */ 11).then(__webpack_require__.bind(__webpack_require__, 81011));
        await (0,_action_io_js__WEBPACK_IMPORTED_MODULE_2__/* .writeSummary */ .S)(await companionActionSummary(root, env, payload));
    }
    console.log(`Offing CI: ${result.decision.status} (${result.decision.reason})`);
    process.exitCode = result.decision.exitCode;
}
//# sourceMappingURL=ci.js.map
__webpack_async_result__();
} catch(e) { __webpack_async_result__(e); } });

/***/ })

};
