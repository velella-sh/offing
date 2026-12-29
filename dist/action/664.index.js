export const id = 664;
export const ids = [664];
export const modules = {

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
/* harmony import */ var _diff_js__WEBPACK_IMPORTED_MODULE_1__ = __webpack_require__(82114);
/* harmony import */ var _evaluate_js__WEBPACK_IMPORTED_MODULE_2__ = __webpack_require__(8283);
/* harmony import */ var _refs_js__WEBPACK_IMPORTED_MODULE_3__ = __webpack_require__(58190);
/* harmony import */ var _scan_js__WEBPACK_IMPORTED_MODULE_4__ = __webpack_require__(621);
var __webpack_async_dependencies__ = __webpack_handle_async_dependencies__([_velella_ebb_registry__WEBPACK_IMPORTED_MODULE_0__, _diff_js__WEBPACK_IMPORTED_MODULE_1__, _refs_js__WEBPACK_IMPORTED_MODULE_3__, _scan_js__WEBPACK_IMPORTED_MODULE_4__]);
([_velella_ebb_registry__WEBPACK_IMPORTED_MODULE_0__, _diff_js__WEBPACK_IMPORTED_MODULE_1__, _refs_js__WEBPACK_IMPORTED_MODULE_3__, _scan_js__WEBPACK_IMPORTED_MODULE_4__] = __webpack_async_dependencies__.then ? (await __webpack_async_dependencies__)() : __webpack_async_dependencies__);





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
            ...(0,_evaluate_js__WEBPACK_IMPORTED_MODULE_2__/* .evaluateCiDecision */ .m)({ unavailable: "error", reason }, policy, "high"),
            event: eventScope(options, { kind: "error", reason }),
        },
        ...(detail ? { detail } : {}),
    };
}
function resolveScope(root, options) {
    try {
        if ((0,_diff_js__WEBPACK_IMPORTED_MODULE_1__/* .git */ .$Y)(root, ["rev-parse", "--show-prefix"]).toString().trim() !== "") {
            return { kind: "error", reason: "repository-root-required" };
        }
    }
    catch (error) {
        if (error instanceof _diff_js__WEBPACK_IMPORTED_MODULE_1__/* .DiffError */ .a2)
            return { kind: "error", reason: "git-repository-required" };
        throw error;
    }
    if (options.event.event === "unsupported" && !options.fullScan && !(options.base && options.head)) {
        return { kind: "inconclusive", reason: "unsupported-event" };
    }
    return (0,_refs_js__WEBPACK_IMPORTED_MODULE_3__/* .resolveCiRange */ .k)(root, options.event, options);
}
async function evaluateRange(options, range, threshold, today, event) {
    const { root, mode } = options;
    const { before, after, evidence, report, provenance, policyDigest, configuredThreshold } = await (0,_scan_js__WEBPACK_IMPORTED_MODULE_4__/* .scanCiRange */ .F)(root, range, { ...options, today });
    const effectiveThreshold = options.threshold ?? configuredThreshold ?? threshold;
    const coverage = mergeCoverage(before, after);
    const unavailable = missingCoverage(before, after, coverage);
    const needsBase = range.kind === "full" && mode === "protect"
        ? { unavailable: "inconclusive", reason: "protect-requires-base" }
        : undefined;
    const context = range.kind === "range" ? { scope: { base: range.base, head: range.head }, provenance } : undefined;
    const decision = (0,_evaluate_js__WEBPACK_IMPORTED_MODULE_2__/* .evaluateCiDecision */ .m)(needsBase ?? unavailable ?? evidence, ciPolicy(mode, effectiveThreshold), effectiveThreshold, context);
    return {
        decision: { ...decision, event, coverage, provenance, policyDigest, severityThreshold: effectiveThreshold },
        ...(needsBase || unavailable ? {} : { report }),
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
                    ...(0,_evaluate_js__WEBPACK_IMPORTED_MODULE_2__/* .evaluateCiDecision */ .m)({ unavailable: range.kind, reason: range.reason }, policy, threshold),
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
/* harmony import */ var _version_js__WEBPACK_IMPORTED_MODULE_13__ = __webpack_require__(9161);
/* harmony import */ var _evidence_js__WEBPACK_IMPORTED_MODULE_11__ = __webpack_require__(13529);
/* harmony import */ var _snapshot_js__WEBPACK_IMPORTED_MODULE_12__ = __webpack_require__(52832);
var __webpack_async_dependencies__ = __webpack_handle_async_dependencies__([_baseline_js__WEBPACK_IMPORTED_MODULE_3__, _config_js__WEBPACK_IMPORTED_MODULE_5__, _detectors_index_js__WEBPACK_IMPORTED_MODULE_6__, _diff_js__WEBPACK_IMPORTED_MODULE_7__, _ebb_data_js__WEBPACK_IMPORTED_MODULE_8__, _engine_index_js__WEBPACK_IMPORTED_MODULE_9__, _fleet_policy_load_js__WEBPACK_IMPORTED_MODULE_10__, _evidence_js__WEBPACK_IMPORTED_MODULE_11__, _snapshot_js__WEBPACK_IMPORTED_MODULE_12__]);
([_baseline_js__WEBPACK_IMPORTED_MODULE_3__, _config_js__WEBPACK_IMPORTED_MODULE_5__, _detectors_index_js__WEBPACK_IMPORTED_MODULE_6__, _diff_js__WEBPACK_IMPORTED_MODULE_7__, _ebb_data_js__WEBPACK_IMPORTED_MODULE_8__, _engine_index_js__WEBPACK_IMPORTED_MODULE_9__, _fleet_policy_load_js__WEBPACK_IMPORTED_MODULE_10__, _evidence_js__WEBPACK_IMPORTED_MODULE_11__, _snapshot_js__WEBPACK_IMPORTED_MODULE_12__] = __webpack_async_dependencies__.then ? (await __webpack_async_dependencies__)() : __webpack_async_dependencies__);














async function repositoryFile(root, path) {
    const cleanRoot = await (0,node_fs_promises__WEBPACK_IMPORTED_MODULE_0__.realpath)(root);
    const file = await (0,node_fs_promises__WEBPACK_IMPORTED_MODULE_0__.realpath)((0,node_path__WEBPACK_IMPORTED_MODULE_2__.resolve)(root, path));
    const inside = (0,node_path__WEBPACK_IMPORTED_MODULE_2__.relative)(cleanRoot, file);
    if (!inside || inside === ".." || inside.startsWith(".." + node_path__WEBPACK_IMPORTED_MODULE_2__.sep) || (0,node_path__WEBPACK_IMPORTED_MODULE_2__.isAbsolute)(inside)) {
        throw new Error("CI configuration files must stay within the scanned commit.");
    }
    return file;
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
async function scanCiRange(root, range, options) {
    const directory = await (0,node_fs_promises__WEBPACK_IMPORTED_MODULE_0__.mkdtemp)((0,node_path__WEBPACK_IMPORTED_MODULE_2__.join)((0,node_os__WEBPACK_IMPORTED_MODULE_1__.tmpdir)(), "offing-ci-"));
    try {
        const repository = await (0,_snapshot_js__WEBPACK_IMPORTED_MODULE_12__/* .ciSnapshotRepository */ .f)(root, directory);
        const head = await (0,node_fs_promises__WEBPACK_IMPORTED_MODULE_0__.mkdtemp)((0,node_path__WEBPACK_IMPORTED_MODULE_2__.join)(directory, "head-"));
        (0,_diff_js__WEBPACK_IMPORTED_MODULE_7__/* .exportRef */ .WM)(repository, range.head, head);
        const { active, config, policy, baseline } = await snapshotInputs(root, head, options);
        const provenance = {
            evaluatedAt: options.today + "T00:00:00.000Z",
            engineVersion: _version_js__WEBPACK_IMPORTED_MODULE_13__/* .VERSION */ .x,
            ebbDataVersion: active.info.version,
        };
        const scan = (snapshot) => (0,_engine_index_js__WEBPACK_IMPORTED_MODULE_9__/* .scanRepository */ .Gw)(snapshot, _detectors_index_js__WEBPACK_IMPORTED_MODULE_6__/* .builtInDetectors */ .j, {
            scannedAt: provenance.evaluatedAt,
            dataVersion: provenance.ebbDataVersion,
            noCache: true,
            repositorySettings: { kubeVersion: config?.kubeVersion, selfHostedLabels: config?.selfHostedLabels },
        });
        const after = await scan(head);
        const before = range.kind === "range"
            ? await scanBase(directory, repository, range.base, scan)
            : { schemaVersion: after.schemaVersion, root: head, scannedAt: after.scannedAt, findings: [], diagnostics: [] };
        const evaluated = await (0,_evidence_js__WEBPACK_IMPORTED_MODULE_11__/* .evaluateCiEvidence */ .x)(before, after, {
            config,
            policy,
            baseline,
            today: options.today,
            baselineOptions: options.baselineOptions,
            rules: options.rules,
            enforceIntroducedRules: true,
        });
        const policyDigest = (0,node_crypto__WEBPACK_IMPORTED_MODULE_4__.createHash)("sha256")
            .update(JSON.stringify([policy, options.rules, baseline, options.baselineOptions, config?.ignore]))
            .digest("hex");
        return { ...evaluated, before, after, provenance, policyDigest, configuredThreshold: config?.failOn };
    }
    finally {
        await (0,node_fs_promises__WEBPACK_IMPORTED_MODULE_0__.rm)(directory, { recursive: true, force: true });
    }
}
async function scanBase(directory, root, ref, scan) {
    const snapshot = await (0,node_fs_promises__WEBPACK_IMPORTED_MODULE_0__.mkdtemp)((0,node_path__WEBPACK_IMPORTED_MODULE_2__.join)(directory, "base-"));
    (0,_diff_js__WEBPACK_IMPORTED_MODULE_7__/* .exportRef */ .WM)(root, ref, snapshot);
    return scan(snapshot);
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







async function decide(input, env) {
    try {
        const event = env.GITHUB_EVENT_PATH
            ? JSON.parse(await (0,node_fs_promises__WEBPACK_IMPORTED_MODULE_0__.readFile)(env.GITHUB_EVENT_PATH, "utf8"))
            : undefined;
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
    const result = await decide({ root, event, mode: "protect" }, env);
    const report = await (0,_ci_gate_render_js__WEBPACK_IMPORTED_MODULE_5__/* .writeCiReport */ .U6)((0,node_path__WEBPACK_IMPORTED_MODULE_1__.resolve)(env.RUNNER_TEMP ?? workspace, "offing-ci-decision.json"), (0,_ci_gate_render_js__WEBPACK_IMPORTED_MODULE_5__/* .renderCiDecision */ .r_)(result.decision));
    await (0,_action_io_js__WEBPACK_IMPORTED_MODULE_2__/* .setOutput */ .u)("ci-decision-path", report);
    await (0,_action_io_js__WEBPACK_IMPORTED_MODULE_2__/* .writeSummary */ .S)((0,_ci_gate_render_js__WEBPACK_IMPORTED_MODULE_5__/* .renderCiSummary */ .Jd)(result.decision));
    console.log(`Offing CI: ${result.decision.status} (${result.decision.reason})`);
    process.exitCode = result.decision.exitCode;
}
//# sourceMappingURL=ci.js.map
__webpack_async_result__();
} catch(e) { __webpack_async_result__(e); } });

/***/ })

};
