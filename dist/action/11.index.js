export const id = 11;
export const ids = [11];
export const modules = {

/***/ 85134:
/***/ ((__unused_webpack___webpack_module__, __webpack_exports__, __webpack_require__) => {

/* harmony export */ __webpack_require__.d(__webpack_exports__, {
/* harmony export */   W: () => (/* binding */ compareActionLocks)
/* harmony export */ });
function key(entry) {
    return JSON.stringify([entry.workspace, entry.identity, entry.slot, entry.declared]);
}
function actionSlots(input) {
    const slots = new Map();
    for (const entry of input) {
        if (entry.ecosystem !== "actions")
            continue;
        const slot = key(entry);
        const found = slots.get(slot);
        if (found)
            found.push(entry);
        else
            slots.set(slot, [entry]);
    }
    return slots;
}
function compareActionLocks(base, head, locks) {
    if ([locks.base, locks.head].some((status) => status === "invalid" || status === "unsupported"))
        return [];
    const previous = actionSlots(base);
    const current = actionSlots(head);
    const changes = new Map();
    for (const slot of [...current.keys()].sort()) {
        const prior = previous.get(slot);
        const [before] = prior ?? [];
        const entries = current.get(slot) ?? [];
        const [after] = entries;
        if (prior?.length !== 1 || entries.length !== 1 || !before || !after)
            continue;
        const workflow = after.lock?.workflow ?? before.lock?.workflow;
        if (!workflow)
            continue;
        const kind = !before.lock
            ? "coverage-added"
            : !after.lock
                ? "coverage-removed"
                : before.effective !== after.effective
                    ? "commit-changed"
                    : undefined;
        const pin = `${after.identity}@${after.declared}`;
        if (kind)
            changes.set(JSON.stringify([workflow, pin, kind]), { kind, workflow, pin, base: before, head: after });
    }
    return [...changes.values()];
}
//# sourceMappingURL=compare.js.map

/***/ }),

/***/ 36016:
/***/ ((__unused_webpack___webpack_module__, __webpack_exports__, __webpack_require__) => {

/* harmony export */ __webpack_require__.d(__webpack_exports__, {
/* harmony export */   i: () => (/* binding */ indirectLockOccurrences)
/* harmony export */ });
/* harmony import */ var _reader_js__WEBPACK_IMPORTED_MODULE_0__ = __webpack_require__(43098);

/** Only walk graph roots independently observed in the workflow or a ref-bound local composite. */
function pinRoots(occurrences) {
    const roots = new Map();
    for (const occurrence of occurrences) {
        if (!occurrence.lock)
            continue;
        const workflow = occurrence.lock.workflow;
        const repo = occurrence.identity.split("/").slice(0, 2).join("/");
        const key = (0,_reader_js__WEBPACK_IMPORTED_MODULE_0__/* .canonicalPin */ .cF)(`${repo}@${occurrence.declared}`);
        if (!key)
            continue;
        const pins = roots.get(workflow) ?? new Set();
        pins.add(key);
        roots.set(workflow, pins);
    }
    return roots;
}
function occurrenceFor(workflow, key, parents, commit, line) {
    const separator = key.indexOf("@");
    return {
        ecosystem: "actions",
        identity: key.slice(0, separator),
        workspace: ".",
        slot: JSON.stringify([workflow, "locked-transitive", key]),
        declared: key.slice(separator + 1),
        effective: commit,
        location: { path: _reader_js__WEBPACK_IMPORTED_MODULE_0__/* .lockfilePath */ .VV, line },
        source: "lockfile",
        via: [workflow, ...parents],
        lock: { path: _reader_js__WEBPACK_IMPORTED_MODULE_0__/* .lockfilePath */ .VV, line, workflow, edge: "indirect" },
    };
}
function indirectLockOccurrences(lock, direct) {
    if (lock.status !== "parsed")
        return [];
    const output = [];
    for (const [workflow, roots] of pinRoots(direct)) {
        const enrolled = lock.workflows.get(workflow);
        if (!enrolled)
            continue;
        const queue = [...roots].sort().map((key) => ({ key, parents: [] }));
        const seen = new Set(roots);
        for (const { key, parents } of queue) {
            const entry = lock.dependencies.get(key);
            if (!entry || !enrolled.has(key))
                continue;
            if (parents.length)
                output.push(occurrenceFor(workflow, key, parents, entry.commit, entry.line));
            if (parents.length >= 10)
                continue;
            for (const child of entry.uses) {
                if (seen.has(child))
                    continue;
                seen.add(child);
                queue.push({ key: child, parents: [...parents, key] });
            }
        }
    }
    return output;
}
//# sourceMappingURL=edges.js.map

/***/ }),

/***/ 17825:
/***/ ((__unused_webpack___webpack_module__, __webpack_exports__, __webpack_require__) => {

/* harmony export */ __webpack_require__.d(__webpack_exports__, {
/* harmony export */   G: () => (/* binding */ resolveActionLock)
/* harmony export */ });
/* harmony import */ var _detectors_github_actions_reference_js__WEBPACK_IMPORTED_MODULE_1__ = __webpack_require__(91252);
/* harmony import */ var _reader_js__WEBPACK_IMPORTED_MODULE_0__ = __webpack_require__(43098);


function resolveActionLock(occurrence, lock) {
    if (occurrence.ecosystem !== "actions")
        return occurrence;
    const { declared, identity, location, via } = occurrence;
    const fullPin = _detectors_github_actions_reference_js__WEBPACK_IMPORTED_MODULE_1__/* .SHA_PATTERN */ .yw.test(declared);
    const literal = occurrence;
    // Called reusable workflows own their dependency coverage, as do mutable local ./ composites.
    if (identity.includes("/.github/workflows/"))
        return literal;
    if (via?.some((part) => part.startsWith("./")))
        return literal;
    if (lock.status === "missing")
        return literal;
    if (lock.status !== "parsed")
        return fullPin ? literal : { ...occurrence, unresolved: "missing-evidence" };
    const workflow = via?.[0] ?? location.path;
    const enrollment = lock.workflows.get(workflow);
    if (!enrollment)
        return literal;
    const repository = identity.split("/").slice(0, 2).join("/");
    const pin = (0,_reader_js__WEBPACK_IMPORTED_MODULE_0__/* .canonicalPin */ .cF)(`${repository}@${declared}`);
    const entry = pin && enrollment.has(pin) ? lock.dependencies.get(pin) : undefined;
    if (!entry || (fullPin && entry.commit !== declared.toLowerCase())) {
        return { ...occurrence, unresolved: "missing-evidence" };
    }
    return {
        ...occurrence,
        effective: entry.commit,
        lock: { path: _reader_js__WEBPACK_IMPORTED_MODULE_0__/* .lockfilePath */ .VV, line: entry.line, workflow, edge: via ? "indirect" : "direct" },
    };
}
//# sourceMappingURL=resolve.js.map

/***/ }),

/***/ 81011:
/***/ ((__webpack_module__, __webpack_exports__, __webpack_require__) => {

__webpack_require__.a(__webpack_module__, async (__webpack_handle_async_dependencies__, __webpack_async_result__) => { try {
/* harmony export */ __webpack_require__.d(__webpack_exports__, {
/* harmony export */   companionActionSummary: () => (/* binding */ companionActionSummary)
/* harmony export */ });
/* harmony import */ var _diff_js__WEBPACK_IMPORTED_MODULE_0__ = __webpack_require__(82114);
/* harmony import */ var _ci_gate_github_js__WEBPACK_IMPORTED_MODULE_4__ = __webpack_require__(83503);
/* harmony import */ var _merge_result_review_refs_js__WEBPACK_IMPORTED_MODULE_3__ = __webpack_require__(14297);
/* harmony import */ var _upgrade_completeness_render_js__WEBPACK_IMPORTED_MODULE_1__ = __webpack_require__(14065);
/* harmony import */ var _patch_js__WEBPACK_IMPORTED_MODULE_2__ = __webpack_require__(11610);
/* harmony import */ var _summary_js__WEBPACK_IMPORTED_MODULE_5__ = __webpack_require__(68984);
var __webpack_async_dependencies__ = __webpack_handle_async_dependencies__([_diff_js__WEBPACK_IMPORTED_MODULE_0__, _upgrade_completeness_render_js__WEBPACK_IMPORTED_MODULE_1__, _patch_js__WEBPACK_IMPORTED_MODULE_2__]);
([_diff_js__WEBPACK_IMPORTED_MODULE_0__, _upgrade_completeness_render_js__WEBPACK_IMPORTED_MODULE_1__, _patch_js__WEBPACK_IMPORTED_MODULE_2__] = __webpack_async_dependencies__.then ? (await __webpack_async_dependencies__)() : __webpack_async_dependencies__);






const unavailable = "\n\n### Dependency upgrade verification\n\nComparison evidence unavailable.\n";
function originalBase(root, base, head) {
    const comparison = (0,_diff_js__WEBPACK_IMPORTED_MODULE_0__/* .git */ .$Y)(root, ["merge-base", "--all", base, head]).toString().trim();
    if (!(0,_merge_result_review_refs_js__WEBPACK_IMPORTED_MODULE_3__/* .immutableCommit */ .K)(comparison))
        throw new Error("Missing unique comparison base");
    return comparison;
}
async function companionActionSummary(root, env, payload) {
    const { GITHUB_EVENT_NAME: event, GITHUB_SHA: result } = env;
    if (event !== "pull_request" && event !== "pull_request_target" && event !== "merge_group")
        return unavailable;
    const refs = (0,_ci_gate_github_js__WEBPACK_IMPORTED_MODULE_4__/* .githubRefs */ .w)(event, payload);
    if (!(0,_merge_result_review_refs_js__WEBPACK_IMPORTED_MODULE_3__/* .immutableCommit */ .K)(refs.base) || !(0,_merge_result_review_refs_js__WEBPACK_IMPORTED_MODULE_3__/* .immutableCommit */ .K)(refs.head))
        return unavailable;
    try {
        const base = event === "merge_group" ? refs.base : originalBase(root, refs.base, refs.head);
        const merge = (0,_merge_result_review_refs_js__WEBPACK_IMPORTED_MODULE_3__/* .mergeEventRefs */ .L)(event, payload, { comparisonBase: base, ...(result ? { result } : {}) });
        let exceptions = [];
        const report = await (0,_upgrade_completeness_render_js__WEBPACK_IMPORTED_MODULE_1__/* .inspectUpgradeRefs */ .BT)({
            root,
            base,
            head: refs.head,
            merge,
            onExceptions: (entries) => {
                exceptions = entries;
            },
        });
        const patch = report.merge?.status === "reviewed" && report.merge.attribution === "pull-request"
            ? await (0,_patch_js__WEBPACK_IMPORTED_MODULE_2__/* .companionPatch */ .z)(root, report.head, report.groups)
            : undefined;
        return (0,_summary_js__WEBPACK_IMPORTED_MODULE_5__/* .renderCompanion */ .h)(report, { exceptions, ...(patch ? { patch } : {}) });
    }
    catch {
        return unavailable;
    }
}
//# sourceMappingURL=adapter.js.map
__webpack_async_result__();
} catch(e) { __webpack_async_result__(e); } });

/***/ }),

/***/ 11610:
/***/ ((__webpack_module__, __webpack_exports__, __webpack_require__) => {

__webpack_require__.a(__webpack_module__, async (__webpack_handle_async_dependencies__, __webpack_async_result__) => { try {
/* harmony export */ __webpack_require__.d(__webpack_exports__, {
/* harmony export */   z: () => (/* binding */ companionPatch)
/* harmony export */ });
/* unused harmony export remainingActionRefs */
/* harmony import */ var node_fs_promises__WEBPACK_IMPORTED_MODULE_0__ = __webpack_require__(51455);
/* harmony import */ var node_os__WEBPACK_IMPORTED_MODULE_1__ = __webpack_require__(48161);
/* harmony import */ var node_path__WEBPACK_IMPORTED_MODULE_2__ = __webpack_require__(76760);
/* harmony import */ var _ci_gate_snapshot_js__WEBPACK_IMPORTED_MODULE_3__ = __webpack_require__(52832);
/* harmony import */ var _detectors_github_actions_js__WEBPACK_IMPORTED_MODULE_4__ = __webpack_require__(20952);
/* harmony import */ var _diff_js__WEBPACK_IMPORTED_MODULE_5__ = __webpack_require__(82114);
/* harmony import */ var _engine_index_js__WEBPACK_IMPORTED_MODULE_6__ = __webpack_require__(4720);
/* harmony import */ var _fix_outcome_verification_render_js__WEBPACK_IMPORTED_MODULE_12__ = __webpack_require__(88106);
/* harmony import */ var _fix_outcome_verification_targets_js__WEBPACK_IMPORTED_MODULE_7__ = __webpack_require__(60694);
/* harmony import */ var _fix_outcome_verification_verify_js__WEBPACK_IMPORTED_MODULE_8__ = __webpack_require__(44871);
/* harmony import */ var _fix_github_actions_js__WEBPACK_IMPORTED_MODULE_9__ = __webpack_require__(79328);
/* harmony import */ var _fix_index_js__WEBPACK_IMPORTED_MODULE_10__ = __webpack_require__(8557);
/* harmony import */ var _github_action_diff_js__WEBPACK_IMPORTED_MODULE_11__ = __webpack_require__(87647);
var __webpack_async_dependencies__ = __webpack_handle_async_dependencies__([_ci_gate_snapshot_js__WEBPACK_IMPORTED_MODULE_3__, _detectors_github_actions_js__WEBPACK_IMPORTED_MODULE_4__, _diff_js__WEBPACK_IMPORTED_MODULE_5__, _engine_index_js__WEBPACK_IMPORTED_MODULE_6__, _fix_outcome_verification_targets_js__WEBPACK_IMPORTED_MODULE_7__, _fix_outcome_verification_verify_js__WEBPACK_IMPORTED_MODULE_8__, _fix_github_actions_js__WEBPACK_IMPORTED_MODULE_9__, _fix_index_js__WEBPACK_IMPORTED_MODULE_10__, _github_action_diff_js__WEBPACK_IMPORTED_MODULE_11__]);
([_ci_gate_snapshot_js__WEBPACK_IMPORTED_MODULE_3__, _detectors_github_actions_js__WEBPACK_IMPORTED_MODULE_4__, _diff_js__WEBPACK_IMPORTED_MODULE_5__, _engine_index_js__WEBPACK_IMPORTED_MODULE_6__, _fix_outcome_verification_targets_js__WEBPACK_IMPORTED_MODULE_7__, _fix_outcome_verification_verify_js__WEBPACK_IMPORTED_MODULE_8__, _fix_github_actions_js__WEBPACK_IMPORTED_MODULE_9__, _fix_index_js__WEBPACK_IMPORTED_MODULE_10__, _github_action_diff_js__WEBPACK_IMPORTED_MODULE_11__] = __webpack_async_dependencies__.then ? (await __webpack_async_dependencies__)() : __webpack_async_dependencies__);













function remainingActionRefs(groups) {
    return groups.flatMap(({ ecosystem, basis, identity, from, to, evidence }) => ecosystem === "actions" && basis === "declared"
        ? evidence.flatMap(({ head, decision }) => decision.status === "remaining" && head.source === "workflow"
            ? [{ location: head.location, identity, from, to }]
            : [])
        : []);
}
function lineKey(path, line) {
    return JSON.stringify([path, line]);
}
function provenLines(remaining) {
    const lines = new Map();
    for (const candidate of remaining) {
        const { path, line } = candidate.location;
        const key = lineKey(path, line);
        lines.set(key, [...(lines.get(key) ?? []), candidate]);
    }
    return new Map([...lines].flatMap(([key, candidates]) => (candidates.length === 1 && candidates[0] ? [[key, candidates[0]]] : [])));
}
function matchesTransition(target, finding, anchor, pins) {
    if (!target || !finding || !anchor)
        return false;
    const bump = (0,_fix_github_actions_js__WEBPACK_IMPORTED_MODULE_9__/* .actionBump */ .J5)(finding, anchor, pins);
    return bump?.action === target.identity && bump.from === target.from && bump.to === target.to;
}
async function verifiedPatch(root, remaining) {
    const scan = (directory, scannedAt) => (0,_engine_index_js__WEBPACK_IMPORTED_MODULE_6__/* .scanRepository */ .Gw)(directory, [_detectors_github_actions_js__WEBPACK_IMPORTED_MODULE_4__/* .githubActionsDetector */ .pV], { noCache: true, ...(scannedAt ? { scannedAt } : {}) });
    const before = await scan(root);
    const lines = provenLines(remaining);
    const findings = before.findings.filter(({ location }) => location.line !== undefined && lines.has(lineKey(location.path, location.line)));
    if (findings.length === 0)
        return undefined;
    const plan = await (0,_fix_index_js__WEBPACK_IMPORTED_MODULE_10__.planFixReport)({ ...before, findings }, [_fix_github_actions_js__WEBPACK_IMPORTED_MODULE_9__/* .githubActionsUsesFixer */ .RP]);
    if (plan.patches.length === 0)
        return undefined;
    const proposed = (0,_fix_index_js__WEBPACK_IMPORTED_MODULE_10__/* .renderPatches */ .jf)(plan.patches);
    if (proposed.length > 3000)
        return undefined;
    const targets = (0,_fix_outcome_verification_targets_js__WEBPACK_IMPORTED_MODULE_7__/* .recordFixTargets */ .p)(before.findings, plan);
    if (targets.length === 0)
        return undefined;
    if (!(await exactTransitions(plan.patches, targets, findings, lines)))
        return undefined;
    const outcome = await (0,_fix_outcome_verification_verify_js__WEBPACK_IMPORTED_MODULE_8__/* .evaluateFix */ .X)(before, targets, plan.patches, (directory) => scan(directory, before.scannedAt));
    return (0,_fix_outcome_verification_render_js__WEBPACK_IMPORTED_MODULE_12__/* .fixVerified */ .K)(outcome) ? proposed : undefined;
}
async function exactTransitions(patches, targets, findings, lines) {
    const pins = await (0,_detectors_github_actions_js__WEBPACK_IMPORTED_MODULE_4__/* .loadShaRegistry */ .uV)();
    for (const patch of patches) {
        const replacements = (0,_github_action_diff_js__WEBPACK_IMPORTED_MODULE_11__/* .suggestionsFromPatch */ .Og)(patch.path, patch.diff, true);
        if (!replacements.length || patch.warnings?.length)
            return false;
        for (const entry of replacements) {
            if (entry.line !== entry.startLine || entry.replacement.length !== 1)
                return false;
            const target = lines.get(lineKey(patch.path, entry.line));
            const selected = targets.find((item) => item.path === patch.path && item.line === entry.line);
            const finding = findings.find((item) => item.ruleId === selected?.ruleId && item.location.path === patch.path && item.location.line === entry.line);
            if (!matchesTransition(target, finding, selected?.anchor, pins))
                return false;
        }
    }
    return true;
}
async function companionPatch(root, head, groups) {
    const remaining = remainingActionRefs(groups);
    if (remaining.length === 0 || remaining.length > 6)
        return undefined;
    const temporary = await (0,node_fs_promises__WEBPACK_IMPORTED_MODULE_0__.mkdtemp)((0,node_path__WEBPACK_IMPORTED_MODULE_2__.join)((0,node_os__WEBPACK_IMPORTED_MODULE_1__.tmpdir)(), "offing-companion-patch-"));
    try {
        const objects = await (0,_ci_gate_snapshot_js__WEBPACK_IMPORTED_MODULE_3__/* .ciSnapshotRepository */ .f)(root, temporary);
        const tree = await (0,node_fs_promises__WEBPACK_IMPORTED_MODULE_0__.mkdtemp)((0,node_path__WEBPACK_IMPORTED_MODULE_2__.join)(temporary, "head-"));
        (0,_diff_js__WEBPACK_IMPORTED_MODULE_5__/* .exportRef */ .WM)(objects, head, tree);
        return await verifiedPatch(tree, remaining);
    }
    catch {
        return undefined;
    }
    finally {
        await (0,node_fs_promises__WEBPACK_IMPORTED_MODULE_0__.rm)(temporary, { force: true, recursive: true });
    }
}
//# sourceMappingURL=patch.js.map
__webpack_async_result__();
} catch(e) { __webpack_async_result__(e); } });

/***/ }),

/***/ 68984:
/***/ ((__unused_webpack___webpack_module__, __webpack_exports__, __webpack_require__) => {


// EXPORTS
__webpack_require__.d(__webpack_exports__, {
  h: () => (/* binding */ renderCompanion)
});

// EXTERNAL MODULE: ./dist/src/upgrade-completeness/scope.js
var scope = __webpack_require__(67897);
;// CONCATENATED MODULE: ./dist/src/dependency-bot-companion/groups.js

function transitionKey(group) {
    return JSON.stringify([(0,scope/* scopeKey */.OD)(group), group.basis, group.from, group.to]);
}
function unique(values, compare) {
    return [...new Set(values)].sort(compare);
}
function companionGroups(upgrades, proposals = [], exceptions = []) {
    return upgrades.map((upgrade) => {
        const paths = unique(upgrade.evidence.map(({ head }) => head.location.path));
        const key = transitionKey(upgrade);
        const overlap = proposals
            .filter((proposal) => Number.isSafeInteger(proposal.number) &&
            proposal.number > 0 &&
            transitionKey(proposal.upgrade) === key &&
            proposal.paths.some((path) => paths.includes(path)))
            .map(({ number }) => number);
        const excluded = exceptions
            .filter((entry) => entry.exception && (0,scope/* scopeKey */.OD)(entry) === (0,scope/* scopeKey */.OD)(upgrade))
            .map(({ location, exception }) => `${location.path}:${location.line} (${exception})`);
        return { upgrade, paths, overlap: unique(overlap, (a, b) => a - b), exceptions: unique(excluded) };
    });
}
//# sourceMappingURL=groups.js.map
;// CONCATENATED MODULE: ./dist/src/dependency-bot-companion/summary.js

const rowLimit = 12;
const detailLimit = 6;
const unsafeControls = /[\p{Cc}\p{Bidi_Control}]/gu;
function safe(value) {
    const clean = value.replace(unsafeControls, " ");
    const clipped = clean.length > 180 ? `${clean.slice(0, 180)}…` : clean;
    return clipped.replace(/[!"#$%&'()*+:;<=>?@[\]\\^`{|}~]/gu, (character) => `&#${character.charCodeAt(0)};`);
}
function bounded(values, format) {
    const text = values.slice(0, detailLimit).map(format).join(", ");
    return values.length > detailLimit ? `${text} (+${values.length - detailLimit} more)` : text;
}
function summary_location({ location: { path, line } }) {
    return `${safe(path)}:${line}`;
}
function mergeNote(merge) {
    if (!merge)
        return "";
    if (merge.status === "unknown")
        return `Merge result unknown (${safe(merge.reason)}).`;
    const attribution = merge.attribution === "group" ? "merge-group attribution" : "pull-request attribution";
    const destination = bounded(merge.destinationOnly, summary_location);
    return `Verified result ${safe(merge.refs.result)} (${attribution})${destination ? ` · destination-only: ${destination}` : ""}.`;
}
function renderCompanion(report, details = {}) {
    const reviewedResult = report.merge?.status === "reviewed" ? report.merge.groups : report.groups;
    const groups = companionGroups(reviewedResult, details.proposals, details.exceptions);
    const header = [
        "### Dependency upgrade verification",
        "",
        mergeNote(report.merge),
        ...(groups.length
            ? ["| Upgrade | Verified occurrences | Paths and evidence |", "| --- | --- | --- |"]
            : ["No comparable upgrade transitions."]),
    ].filter(Boolean);
    for (const { upgrade, paths, overlap, exceptions: excluded } of groups.slice(0, rowLimit)) {
        const { identity, workspace, from, to, updated, total, remaining, unresolved, evidence } = upgrade;
        const unknowns = evidence.filter(({ decision }) => decision.status === "unresolved");
        const details = [
            bounded(paths, safe),
            unknowns.length
                ? `unknown: ${bounded(unknowns, ({ head, decision }) => `${summary_location(head)} (${safe(decision.reason)})`)}`
                : "",
            excluded.length ? `exceptions: ${bounded(excluded, safe)}` : "",
            overlap.length ? `overlap: ${bounded(overlap, (number) => `PR ${number}`)}` : "",
        ]
            .filter(Boolean)
            .join(" · ");
        header.push(`| ${safe(identity)} (${safe(workspace)}) ${safe(from)} → ${safe(to)} | ${updated}/${total} updated, ${remaining} remaining, ${unresolved} unknown | ${details} |`);
    }
    if (groups.length > rowLimit)
        header.push("", `${groups.length - rowLimit} more upgrades omitted.`);
    appendSupplementary(header, report);
    appendVerification(header, report);
    if (details.patch)
        appendPatch(header, details.patch);
    return `\n\n${header.join("\n")}\n`;
}
function appendSupplementary(lines, report) {
    if (report.unmatched.length)
        lines.push("", `Unmatched evidence: ${bounded(report.unmatched, ({ head, decision }) => `${summary_location(head)} (${safe(decision.reason)})`)}.`);
    if (report.consistency.length)
        lines.push("", `Workflow consistency: ${bounded(report.consistency, (item) => `${summary_location(item.occurrence)} (${safe(item.kind)})`)}.`);
    if (report.lockfile.changes.length)
        lines.push("", `Lockfile changes: ${bounded(report.lockfile.changes, (item) => `${safe(item.workflow)} (${safe(item.kind)})`)}.`);
}
function appendVerification(lines, { verification }) {
    if (!verification)
        return;
    const { migration, support } = verification;
    if (migration.length) {
        lines.push("", "Migration verification: " +
            bounded(migration.flatMap(({ upgrade, configuration, runs }) => [
                ...configuration.map((item) => safe(upgrade.identity) + " " + safe(item.reason) + " (" + safe(item.path) + ":" + item.line + ")"),
                ...runs.map(({ job, evidence }) => safe(job) + " " + safe(evidence.status === "unknown" ? evidence.reason : evidence.conclusion)),
            ]), (item) => item) +
            ".");
    }
    if (support.length)
        lines.push("", "Support coverage: " + bounded(support, describeSupport) + ".");
}
function describeSupport(item) {
    const current = bounded(item.retained, ({ trigger, configuration }) => `${safe(trigger)} ${safe(configuration)}`);
    const scope = `(${safe(item.workspace)}, ${safe(item.trigger)})`;
    const options = item.reviewOptions.length ? " · restore tests or revise the declared support scope" : "";
    return `${safe(item.runtime)} ${safe(item.version)} ${scope}: ${safe(item.reason)}${current ? " · " + current : ""}${options}`;
}
function appendPatch(lines, patch) {
    if (patch.length > 3000 || /[\p{Cc}\p{Bidi_Control}]/u.test(patch.replaceAll("\n", "").replaceAll("\t", "")))
        return;
    const fence = "`".repeat(Math.max(2, ...[...patch.matchAll(/`+/g)].map(([run]) => run.length)) + 1);
    lines.push("", "Verified patch for the pull request head", "", `${fence}diff`, patch.trimEnd(), fence);
}
//# sourceMappingURL=summary.js.map

/***/ }),

/***/ 17131:
/***/ ((__webpack_module__, __webpack_exports__, __webpack_require__) => {

__webpack_require__.a(__webpack_module__, async (__webpack_handle_async_dependencies__, __webpack_async_result__) => { try {
/* harmony export */ __webpack_require__.d(__webpack_exports__, {
/* harmony export */   Q: () => (/* binding */ compareTargetOutcomes)
/* harmony export */ });
/* unused harmony export findingCounts */
/* harmony import */ var _targets_js__WEBPACK_IMPORTED_MODULE_0__ = __webpack_require__(60694);
var __webpack_async_dependencies__ = __webpack_handle_async_dependencies__([_targets_js__WEBPACK_IMPORTED_MODULE_0__]);
_targets_js__WEBPACK_IMPORTED_MODULE_0__ = (__webpack_async_dependencies__.then ? (await __webpack_async_dependencies__)() : __webpack_async_dependencies__)[0];

function findingCounts(findings) {
    const counts = new Map();
    for (const finding of findings) {
        const key = (0,_targets_js__WEBPACK_IMPORTED_MODULE_0__/* .outcomeKey */ ._)(finding);
        counts.set(key, (counts.get(key) ?? 0) + 1);
    }
    return counts;
}
function compareTargetOutcomes(targets, before, after) {
    const initial = findingCounts(before);
    const result = findingCounts(after);
    const targetKeys = new Set(targets.map(({ key }) => key));
    const counts = { resolved: 0, remaining: 0, unknown: 0, introduced: 0, unrelated: 0 };
    for (const { key, ambiguous } of targets) {
        const matches = result.get(key) ?? 0;
        if (matches > 1 || (ambiguous && matches > 0))
            counts.unknown++;
        else if (matches === 1)
            counts.remaining++;
        else
            counts.resolved++;
    }
    for (const [key, count] of result) {
        const earlier = initial.get(key) ?? 0;
        counts.introduced += Math.max(0, count - earlier);
        if (!targetKeys.has(key))
            counts.unrelated += Math.min(count, earlier);
    }
    return counts;
}
//# sourceMappingURL=outcomes.js.map
__webpack_async_result__();
} catch(e) { __webpack_async_result__(e); } });

/***/ }),

/***/ 88106:
/***/ ((__unused_webpack___webpack_module__, __webpack_exports__, __webpack_require__) => {

/* harmony export */ __webpack_require__.d(__webpack_exports__, {
/* harmony export */   K: () => (/* binding */ fixVerified)
/* harmony export */ });
/* unused harmony export renderFixEvaluation */
function renderFixEvaluation(result) {
    if (result.status === "unavailable")
        return `Fix verification unavailable (${result.reason}).`;
    const { resolved, remaining, unknown, introduced, unrelated } = result.outcomes;
    return [
        `Fix verification: ${resolved} resolved, ${remaining} remaining, ${unknown} ambiguous, ${introduced} introduced, ${unrelated} unrelated.`,
        resolved + remaining + unknown === 0 ? "No attributable targets." : "",
        `Repeatable: ${result.repeatable ? "yes" : "no"}.`,
    ]
        .filter(Boolean)
        .join("\n");
}
function fixVerified(result) {
    if (result.status !== "evaluated" || !result.repeatable)
        return false;
    const { resolved, remaining, unknown, introduced } = result.outcomes;
    return resolved > 0 && remaining === 0 && unknown === 0 && introduced === 0;
}
//# sourceMappingURL=render.js.map

/***/ }),

/***/ 60694:
/***/ ((__webpack_module__, __webpack_exports__, __webpack_require__) => {

__webpack_require__.a(__webpack_module__, async (__webpack_handle_async_dependencies__, __webpack_async_result__) => { try {
/* harmony export */ __webpack_require__.d(__webpack_exports__, {
/* harmony export */   _: () => (/* binding */ outcomeKey),
/* harmony export */   p: () => (/* binding */ recordFixTargets)
/* harmony export */ });
/* harmony import */ var _fix_registry_generated_js__WEBPACK_IMPORTED_MODULE_0__ = __webpack_require__(15713);
var __webpack_async_dependencies__ = __webpack_handle_async_dependencies__([_fix_registry_generated_js__WEBPACK_IMPORTED_MODULE_0__]);
_fix_registry_generated_js__WEBPACK_IMPORTED_MODULE_0__ = (__webpack_async_dependencies__.then ? (await __webpack_async_dependencies__)() : __webpack_async_dependencies__)[0];

// Detector, rule and semantic subject survive a move and a version change within the same risk.
function outcomeKey(finding) {
    const { path, jsonPointer } = finding.location;
    return JSON.stringify([finding.detector, finding.ruleId, path, jsonPointer, finding.title, finding.dependencyPath]);
}
function deletedLines(diff) {
    const lines = new Map();
    let oldLine;
    for (const row of diff.split("\n")) {
        const hunk = /^@@ -(\d+)(?:,\d+)? \+/.exec(row);
        if (hunk)
            oldLine = Number(hunk[1]);
        else if (oldLine !== undefined && row.startsWith("-"))
            lines.set(oldLine++, row.slice(1).trim());
        else if (oldLine !== undefined && row.startsWith(" "))
            oldLine++;
    }
    return lines;
}
function plannedLines(plan, available) {
    const editors = new Map(available.filter((fixer) => fixer.covers !== undefined).map((fixer) => [fixer.id, fixer]));
    const edits = new Map();
    for (const patch of plan.patches) {
        const fixer = editors.get(patch.fixer);
        if (!fixer)
            continue;
        const covers = (finding) => fixer.covers?.(finding) === true;
        const positions = edits.get(patch.path) ?? new Map();
        for (const [line, anchor] of deletedLines(patch.diff)) {
            positions.set(line, [...(positions.get(line) ?? []), { anchor, covers }]);
        }
        edits.set(patch.path, positions);
    }
    return edits;
}
function recordFixTargets(findings, plan, available = _fix_registry_generated_js__WEBPACK_IMPORTED_MODULE_0__/* .fixers */ .cF) {
    const edits = plannedLines(plan, available);
    const refusals = new Set(plan.refusals.map(({ findingId }) => findingId));
    const counts = new Map();
    for (const finding of findings) {
        const key = outcomeKey(finding);
        counts.set(key, (counts.get(key) ?? 0) + 1);
    }
    const targets = findings.flatMap((finding) => {
        const { path, line } = finding.location;
        if (line === undefined || refusals.has(finding.id))
            return [];
        const anchor = edits
            .get(path)
            ?.get(line)
            ?.find(({ covers }) => covers(finding))?.anchor;
        if (!anchor)
            return [];
        const key = outcomeKey(finding);
        return [
            Object.freeze({
                ruleId: finding.ruleId,
                path,
                line,
                anchor,
                key,
                reason: "planned-edit",
                ambiguous: (counts.get(key) ?? 0) > 1,
            }),
        ];
    });
    return Object.freeze(targets.sort((a, b) => a.path.localeCompare(b.path) || a.line - b.line || a.key.localeCompare(b.key)));
}
//# sourceMappingURL=targets.js.map
__webpack_async_result__();
} catch(e) { __webpack_async_result__(e); } });

/***/ }),

/***/ 44871:
/***/ ((__webpack_module__, __webpack_exports__, __webpack_require__) => {

__webpack_require__.a(__webpack_module__, async (__webpack_handle_async_dependencies__, __webpack_async_result__) => { try {
/* harmony export */ __webpack_require__.d(__webpack_exports__, {
/* harmony export */   X: () => (/* binding */ evaluateFix)
/* harmony export */ });
/* harmony import */ var node_child_process__WEBPACK_IMPORTED_MODULE_0__ = __webpack_require__(31421);
/* harmony import */ var node_fs_promises__WEBPACK_IMPORTED_MODULE_1__ = __webpack_require__(51455);
/* harmony import */ var node_os__WEBPACK_IMPORTED_MODULE_2__ = __webpack_require__(48161);
/* harmony import */ var node_path__WEBPACK_IMPORTED_MODULE_3__ = __webpack_require__(76760);
/* harmony import */ var node_process__WEBPACK_IMPORTED_MODULE_4__ = __webpack_require__(1708);
/* harmony import */ var node_util__WEBPACK_IMPORTED_MODULE_5__ = __webpack_require__(57975);
/* harmony import */ var _fix_render_patches_js__WEBPACK_IMPORTED_MODULE_7__ = __webpack_require__(54142);
/* harmony import */ var _outcomes_js__WEBPACK_IMPORTED_MODULE_6__ = __webpack_require__(17131);
var __webpack_async_dependencies__ = __webpack_handle_async_dependencies__([_outcomes_js__WEBPACK_IMPORTED_MODULE_6__]);
_outcomes_js__WEBPACK_IMPORTED_MODULE_6__ = (__webpack_async_dependencies__.then ? (await __webpack_async_dependencies__)() : __webpack_async_dependencies__)[0];








const execute = (0,node_util__WEBPACK_IMPORTED_MODULE_5__.promisify)(node_child_process__WEBPACK_IMPORTED_MODULE_0__.execFile);
function signature(scan) {
    return JSON.stringify(scan.findings.map((finding) => JSON.stringify(finding)).sort());
}
async function scanPatch(root, patches, scan) {
    const temporary = await (0,node_fs_promises__WEBPACK_IMPORTED_MODULE_1__.mkdtemp)((0,node_path__WEBPACK_IMPORTED_MODULE_3__.join)((0,node_os__WEBPACK_IMPORTED_MODULE_2__.tmpdir)(), "offing-fix-verify-"));
    const copy = (0,node_path__WEBPACK_IMPORTED_MODULE_3__.join)(temporary, "tree");
    try {
        await (0,node_fs_promises__WEBPACK_IMPORTED_MODULE_1__.cp)(root, copy, {
            recursive: true,
            verbatimSymlinks: true,
            filter: (source) => ![".git", "node_modules"].includes((0,node_path__WEBPACK_IMPORTED_MODULE_3__.basename)(source)),
        });
        if (patches.length > 0) {
            // Clear inherited Git repository overrides so application stays inside the temporary tree.
            const env = Object.fromEntries(Object.entries(node_process__WEBPACK_IMPORTED_MODULE_4__.env).filter(([name]) => !name.startsWith("GIT_")));
            const child = execute("git", ["apply", "--whitespace=nowarn", "-"], { cwd: copy, env });
            child.child.stdin?.on("error", () => { });
            child.child.stdin?.end((0,_fix_render_patches_js__WEBPACK_IMPORTED_MODULE_7__/* .renderPatches */ .j)([...patches]));
            await child;
        }
        return await scan(copy);
    }
    finally {
        await (0,node_fs_promises__WEBPACK_IMPORTED_MODULE_1__.rm)(temporary, { recursive: true, force: true });
    }
}
function incomplete(result, before) {
    return (Boolean(result.coverage?.truncated) ||
        result.diagnostics.length > 0 ||
        result.data?.version !== before.data?.version ||
        result.data?.source !== before.data?.source);
}
async function evaluateFix(before, targets, patches, scan) {
    try {
        const first = await scanPatch(before.root, patches, scan);
        const second = await scanPatch(before.root, patches, scan);
        if ([before, first, second].some((result) => incomplete(result, before))) {
            return { status: "unavailable", reason: "incomplete-scan" };
        }
        return {
            status: "evaluated",
            outcomes: (0,_outcomes_js__WEBPACK_IMPORTED_MODULE_6__/* .compareTargetOutcomes */ .Q)(targets, before.findings, first.findings),
            repeatable: signature(first) === signature(second),
        };
    }
    catch {
        return { status: "unavailable", reason: "snapshot-or-scan-failed" };
    }
}
//# sourceMappingURL=verify.js.map
__webpack_async_result__();
} catch(e) { __webpack_async_result__(e); } });

/***/ }),

/***/ 14297:
/***/ ((__unused_webpack___webpack_module__, __webpack_exports__, __webpack_require__) => {

/* harmony export */ __webpack_require__.d(__webpack_exports__, {
/* harmony export */   K: () => (/* binding */ immutableCommit),
/* harmony export */   L: () => (/* binding */ mergeEventRefs)
/* harmony export */ });
/* harmony import */ var _ci_gate_github_js__WEBPACK_IMPORTED_MODULE_0__ = __webpack_require__(83503);

function immutableCommit(value) {
    return typeof value === "string" && /^(?:[a-f0-9]{40}|[a-f0-9]{64})$/i.test(value) && !/^0+$/.test(value);
}
/** Provider result is the event-bound GitHub SHA, never the current value of a moving merge ref. */
function mergeEventRefs(event, payload, options = {}) {
    const refs = (0,_ci_gate_github_js__WEBPACK_IMPORTED_MODULE_0__/* .githubRefs */ .w)(event, payload);
    if (!immutableCommit(refs.base) || !immutableCommit(refs.head))
        return { kind: "unknown", reason: "invalid-ref" };
    const destination = refs.base.toLowerCase();
    if (event === "merge_group")
        return { kind: "merge-group", destination, result: refs.head.toLowerCase() };
    if (!immutableCommit(options.comparisonBase))
        return { kind: "unknown", reason: "missing-comparison-base" };
    if (!immutableCommit(options.result))
        return { kind: "unknown", reason: "missing-result" };
    return {
        kind: "pull-request",
        source: { base: options.comparisonBase.toLowerCase(), head: refs.head.toLowerCase() },
        destination,
        result: options.result.toLowerCase(),
        fork: refs.event === "fork-pull-request",
    };
}
//# sourceMappingURL=refs.js.map

/***/ }),

/***/ 76871:
/***/ ((__webpack_module__, __webpack_exports__, __webpack_require__) => {

__webpack_require__.a(__webpack_module__, async (__webpack_handle_async_dependencies__, __webpack_async_result__) => { try {
/* harmony export */ __webpack_require__.d(__webpack_exports__, {
/* harmony export */   y: () => (/* binding */ reviewMergeResult)
/* harmony export */ });
/* harmony import */ var _upgrade_completeness_review_js__WEBPACK_IMPORTED_MODULE_1__ = __webpack_require__(26781);
/* harmony import */ var _trees_js__WEBPACK_IMPORTED_MODULE_0__ = __webpack_require__(62118);
var __webpack_async_dependencies__ = __webpack_handle_async_dependencies__([_trees_js__WEBPACK_IMPORTED_MODULE_0__]);
_trees_js__WEBPACK_IMPORTED_MODULE_0__ = (__webpack_async_dependencies__.then ? (await __webpack_async_dependencies__)() : __webpack_async_dependencies__)[0];


async function reviewMergeResult(verified, read) {
    if (verified.status === "unknown")
        return verified;
    const { refs } = verified;
    const [destination, result] = await Promise.all([read(refs.destination), read(refs.result)]);
    const groups = (0,_upgrade_completeness_review_js__WEBPACK_IMPORTED_MODULE_1__/* .reviewUpgrades */ .g)(destination, result);
    if (refs.kind === "merge-group") {
        return { status: "reviewed", refs, attribution: "group", groups, destinationOnly: [] };
    }
    const [original, head] = await Promise.all([read(refs.source.base), read(refs.source.head)]);
    return {
        status: "reviewed",
        refs,
        attribution: "pull-request",
        original: (0,_upgrade_completeness_review_js__WEBPACK_IMPORTED_MODULE_1__/* .reviewUpgrades */ .g)(original, head),
        groups,
        destinationOnly: (0,_trees_js__WEBPACK_IMPORTED_MODULE_0__/* .destinationOnly */ .Jq)(original, destination, result),
    };
}
//# sourceMappingURL=review.js.map
__webpack_async_result__();
} catch(e) { __webpack_async_result__(e); } });

/***/ }),

/***/ 62118:
/***/ ((__webpack_module__, __webpack_exports__, __webpack_require__) => {

__webpack_require__.a(__webpack_module__, async (__webpack_handle_async_dependencies__, __webpack_async_result__) => { try {
/* harmony export */ __webpack_require__.d(__webpack_exports__, {
/* harmony export */   Jq: () => (/* binding */ destinationOnly),
/* harmony export */   XX: () => (/* binding */ verifyResultTree)
/* harmony export */ });
/* unused harmony export resolveComparisonCommit */
/* harmony import */ var _diff_js__WEBPACK_IMPORTED_MODULE_0__ = __webpack_require__(82114);
/* harmony import */ var _upgrade_completeness_scope_js__WEBPACK_IMPORTED_MODULE_2__ = __webpack_require__(67897);
/* harmony import */ var _refs_js__WEBPACK_IMPORTED_MODULE_1__ = __webpack_require__(14297);
var __webpack_async_dependencies__ = __webpack_handle_async_dependencies__([_diff_js__WEBPACK_IMPORTED_MODULE_0__]);
_diff_js__WEBPACK_IMPORTED_MODULE_0__ = (__webpack_async_dependencies__.then ? (await __webpack_async_dependencies__)() : __webpack_async_dependencies__)[0];



function resolveComparisonCommit(root, ref) {
    return (0,_diff_js__WEBPACK_IMPORTED_MODULE_0__/* .git */ .$Y)(root, ["rev-parse", "--verify", "--end-of-options", `${ref}^{commit}`])
        .toString()
        .trim();
}
function validRelationships(root, refs) {
    if (refs.kind === "merge-group") {
        if (refs.destination === refs.result)
            return false;
        (0,_diff_js__WEBPACK_IMPORTED_MODULE_0__/* .git */ .$Y)(root, ["merge-base", "--is-ancestor", refs.destination, refs.result]);
        return true;
    }
    const parents = (0,_diff_js__WEBPACK_IMPORTED_MODULE_0__/* .git */ .$Y)(root, ["show", "-s", "--format=%P", refs.result, "--"]).toString().trim().split(" ");
    if (parents.length !== 2 || parents[0] !== refs.destination || parents[1] !== refs.source.head)
        return false;
    const bases = (0,_diff_js__WEBPACK_IMPORTED_MODULE_0__/* .git */ .$Y)(root, ["merge-base", "--all", refs.destination, refs.source.head]).toString().trim();
    return bases === refs.source.base;
}
function verifyResultTree(root, refs) {
    if (refs.kind === "unknown")
        return { status: "unknown", reason: refs.reason };
    const objects = [
        refs.destination,
        refs.result,
        ...(refs.kind === "pull-request" ? [refs.source.base, refs.source.head] : []),
    ];
    try {
        for (const sha of objects) {
            if (!(0,_refs_js__WEBPACK_IMPORTED_MODULE_1__/* .immutableCommit */ .K)(sha) || resolveComparisonCommit(root, sha) !== sha) {
                return { status: "unknown", reason: "invalid-result-object" };
            }
        }
    }
    catch (error) {
        if (error instanceof _diff_js__WEBPACK_IMPORTED_MODULE_0__/* .DiffError */ .a2)
            return { status: "unknown", reason: "result-object-unavailable" };
        throw error;
    }
    try {
        if (validRelationships(root, refs))
            return { status: "verified", refs };
    }
    catch (error) {
        if (!(error instanceof _diff_js__WEBPACK_IMPORTED_MODULE_0__/* .DiffError */ .a2))
            throw error;
    }
    return { status: "unknown", reason: "unverified-result-relationship" };
}
function signature(occurrence) {
    return JSON.stringify([(0,_upgrade_completeness_scope_js__WEBPACK_IMPORTED_MODULE_2__/* .scopeKey */ .OD)(occurrence), occurrence.slot, occurrence.declared, (0,_upgrade_completeness_scope_js__WEBPACK_IMPORTED_MODULE_2__/* .evidenceRef */ .tK)(occurrence)]);
}
function destinationOnly(original, destination, result) {
    const before = new Set(original.map(signature));
    const upstream = new Set(destination.map(signature));
    const seen = new Set();
    return result.filter((occurrence) => {
        const key = signature(occurrence);
        if (!upstream.has(key) || before.has(key) || seen.has(key))
            return false;
        seen.add(key);
        return true;
    });
}
//# sourceMappingURL=trees.js.map
__webpack_async_result__();
} catch(e) { __webpack_async_result__(e); } });

/***/ }),

/***/ 19109:
/***/ ((__unused_webpack___webpack_module__, __webpack_exports__, __webpack_require__) => {

/* harmony export */ __webpack_require__.d(__webpack_exports__, {
/* harmony export */   SX: () => (/* binding */ verificationJobs),
/* harmony export */   Y_: () => (/* binding */ validationRuntime),
/* harmony export */   en: () => (/* binding */ compareVerificationJob),
/* harmony export */   tv: () => (/* binding */ jobKey)
/* harmony export */ });
/* harmony import */ var yaml__WEBPACK_IMPORTED_MODULE_0__ = __webpack_require__(38815);
/* harmony import */ var _detectors_github_actions_matrix_js__WEBPACK_IMPORTED_MODULE_1__ = __webpack_require__(86212);


const testCommand = /^(?:npm\s+(?:run\s+)?(?:test|check|verify)(?=\s|$|:)|(?:pnpm|yarn|bun)\s+(?:run\s+)?(?:test|check|verify)(?=\s|$|:)|(?:python3?\s+-m\s+)?pytest(?=\s|$)|python3?\s+-m\s+unittest(?=\s|$)|node\s+--test(?=\s|$)|tox(?=\s|$)|(?:uv\s+run|poetry\s+run)\s+pytest(?=\s|$))/u;
function workflowTriggers(root) {
    const events = root.get("on", true);
    const names = (0,yaml__WEBPACK_IMPORTED_MODULE_0__/* .isMap */ .jh)(events) ? events.items.map(({ key }) => key) : (0,yaml__WEBPACK_IMPORTED_MODULE_0__/* .isSeq */ .oP)(events) ? events.items : [events];
    return names.flatMap((entry) => ((0,yaml__WEBPACK_IMPORTED_MODULE_0__/* .isScalar */ .jn)(entry) && typeof entry.value === "string" ? [entry.value] : [])).sort();
}
function filteredEvents(root, triggers) {
    const events = root.get("on", true);
    if (!(0,yaml__WEBPACK_IMPORTED_MODULE_0__/* .isMap */ .jh)(events))
        return [];
    return triggers.filter((trigger) => {
        const value = events.get(trigger, true);
        return ((0,yaml__WEBPACK_IMPORTED_MODULE_0__/* .isMap */ .jh)(value) && ["paths", "paths-ignore", "branches", "branches-ignore", "types"].some((key) => value.has(key)));
    });
}
function inheritedDirectory(map) {
    const defaults = map.get("defaults", true);
    const run = (0,yaml__WEBPACK_IMPORTED_MODULE_0__/* .isMap */ .jh)(defaults) ? defaults.get("run", true) : undefined;
    return (0,yaml__WEBPACK_IMPORTED_MODULE_0__/* .isMap */ .jh)(run) ? run.get("working-directory") : undefined;
}
function readStep(step, lines, directory) {
    if (!(0,yaml__WEBPACK_IMPORTED_MODULE_0__/* .isMap */ .jh)(step))
        return [];
    const run = step.get("run");
    if (typeof run !== "string")
        return [];
    const cwd = step.get("working-directory") ?? directory;
    const line = lines.linePos(step.range?.[0] ?? 0).line;
    return run.split(/\r?\n/u).flatMap((source) => {
        const command = source.trim();
        if (!testCommand.test(command))
            return [];
        return [
            {
                command,
                directory: typeof cwd === "string" ? cwd : null,
                line,
                conditional: condition(step) || /(?:\|\||&&|;|\$\{\{)/u.test(command) || run.includes("\n"),
                advisory: advisory(step),
            },
        ];
    });
}
function condition(map) {
    const value = map.get("if");
    return map.has("if") && value !== true && value !== "${{ true }}";
}
function advisory(map) {
    const value = map.get("continue-on-error");
    return map.has("continue-on-error") && value !== false && value !== "${{ false }}";
}
function validationRuntime(command) {
    return /^(?:python3?|pytest|tox|uv|poetry)\b/u.test(command) ? "python" : "node";
}
function verificationJobs({ path, contents }) {
    if (!path.startsWith(".github/workflows/"))
        return [];
    const lines = new yaml__WEBPACK_IMPORTED_MODULE_0__/* .LineCounter */ .HN();
    const document = (0,yaml__WEBPACK_IMPORTED_MODULE_0__/* .parseDocument */ .Tp)(contents, { lineCounter: lines, prettyErrors: false });
    const root = document.contents;
    if (document.errors.length || !(0,yaml__WEBPACK_IMPORTED_MODULE_0__/* .isMap */ .jh)(root))
        return [];
    const triggers = workflowTriggers(root);
    const filteredTriggers = filteredEvents(root, triggers);
    return (0,_detectors_github_actions_matrix_js__WEBPACK_IMPORTED_MODULE_1__/* .jobEntries */ .IN)(root).flatMap(({ key, value }) => {
        if (!(0,yaml__WEBPACK_IMPORTED_MODULE_0__/* .isMap */ .jh)(value) || !(0,yaml__WEBPACK_IMPORTED_MODULE_0__/* .isScalar */ .jn)(key) || typeof key.value !== "string")
            return [];
        const matrix = (0,_detectors_github_actions_matrix_js__WEBPACK_IMPORTED_MODULE_1__/* .expandMatrix */ .Eh)(document, value);
        const combinations = matrix?.combinations.map((row) => JSON.stringify([...row]
            .sort(([left], [right]) => (left < right ? -1 : Number(left > right)))
            .map(([axis, entry]) => [axis, (0,yaml__WEBPACK_IMPORTED_MODULE_0__/* .isScalar */ .jn)(entry) ? entry.value : null])));
        const steps = value.get("steps", true);
        const directory = inheritedDirectory(value) ?? inheritedDirectory(root) ?? ".";
        return [
            {
                path,
                line: lines.linePos(key.range?.[0] ?? 0).line,
                job: key.value,
                triggers,
                filteredTriggers,
                advisory: advisory(value),
                conditional: condition(value),
                reusable: value.has("uses"),
                opaqueSteps: value.has("steps") && (!(0,yaml__WEBPACK_IMPORTED_MODULE_0__/* .isSeq */ .oP)(steps) || steps.items.some((step) => !(0,yaml__WEBPACK_IMPORTED_MODULE_0__/* .isMap */ .jh)(step))),
                matrix: matrix?.dynamic || combinations?.some((row) => row.includes("null") || row.includes("${{"))
                    ? null
                    : combinations,
                checks: (0,yaml__WEBPACK_IMPORTED_MODULE_0__/* .isSeq */ .oP)(steps) ? steps.items.flatMap((step) => readStep(step, lines, directory)) : [],
            },
        ];
    });
}
function jobKey({ path, job }) {
    return JSON.stringify([path, job]);
}
function stepChange(before, after) {
    if (!after.length)
        return "validation-removed";
    if (!before.advisory && after.every((step) => step.advisory))
        return "validation-advisory";
    if (!before.conditional && after.every((step) => step.conditional))
        return "validation-conditional";
    return undefined;
}
function compareVerificationJob(before, after) {
    if (after?.reusable || after?.opaqueSteps)
        return [{ path: after.path, line: after.line, job: before.job, reason: "configuration-unknown" }];
    const current = after ?? before;
    const change = (reason, line = current.line) => ({
        path: current.path,
        job: current.job,
        line,
        reason,
    });
    const checks = before.checks.flatMap((step) => {
        const matches = after?.checks.filter(({ command, directory }) => command === step.command && directory === step.directory) ?? [];
        const reason = stepChange(step, matches);
        return reason ? [{ ...change(reason, matches[0]?.line ?? step.line), command: step.command }] : [];
    });
    if (!after || !after.checks.length)
        return checks;
    if (!before.advisory && after.advisory)
        checks.push(change("validation-advisory"));
    if ((!before.conditional && after.conditional) ||
        before.triggers.some((trigger) => !before.filteredTriggers.includes(trigger) &&
            (!after.triggers.includes(trigger) || after.filteredTriggers.includes(trigger)))) {
        checks.push(change("validation-conditional"));
    }
    if (after.matrix === null)
        checks.push(change("configuration-unknown"));
    else if (before.matrix?.some((row) => !after.matrix?.includes(row)))
        checks.push(change("matrix-shrunk"));
    return checks;
}
//# sourceMappingURL=config.js.map

/***/ }),

/***/ 53447:
/***/ ((__unused_webpack___webpack_module__, __webpack_exports__, __webpack_require__) => {

/* harmony export */ __webpack_require__.d(__webpack_exports__, {
/* harmony export */   Y: () => (/* binding */ reviewMigrationEvidence)
/* harmony export */ });
/* harmony import */ var _upgrade_completeness_runtimes_js__WEBPACK_IMPORTED_MODULE_0__ = __webpack_require__(30088);
/* harmony import */ var _upgrade_completeness_scope_js__WEBPACK_IMPORTED_MODULE_2__ = __webpack_require__(67897);
/* harmony import */ var _config_js__WEBPACK_IMPORTED_MODULE_1__ = __webpack_require__(19109);
/* harmony import */ var _runs_js__WEBPACK_IMPORTED_MODULE_3__ = __webpack_require__(68993);




function related(job, entry) {
    if (entry.source === "manifest")
        return job.checks.some(({ command, directory }) => (0,_upgrade_completeness_runtimes_js__WEBPACK_IMPORTED_MODULE_0__/* .workflowWorkspace */ .Bw)(directory) === entry.workspace && (0,_config_js__WEBPACK_IMPORTED_MODULE_1__/* .validationRuntime */ .Y_)(command) === entry.ecosystem);
    if (entry.source === "composite")
        return false;
    return job.path === entry.location.path && job.job === entry.job;
}
function migrationProof(upgrade, sha, proofs) {
    const [proof, duplicate] = proofs.filter((entry) => entry.sha === sha &&
        /^[a-f0-9]{64}$/u.test(entry.id) &&
        (0,_upgrade_completeness_scope_js__WEBPACK_IMPORTED_MODULE_2__/* .scopeKey */ .OD)(entry.upgrade) === (0,_upgrade_completeness_scope_js__WEBPACK_IMPORTED_MODULE_2__/* .scopeKey */ .OD)(upgrade) &&
        entry.upgrade.basis === upgrade.basis &&
        entry.upgrade.from === upgrade.from &&
        entry.upgrade.to === upgrade.to);
    if (duplicate)
        return { status: "unknown", reason: "ambiguous-proof" };
    if (!proof)
        return { status: "unknown", reason: "proof-unavailable" };
    return { status: "verified", id: proof.id, verdict: proof.verdict };
}
function jobObservation({ path, job, triggers, matrix }, sha, evidence) {
    const trigger = triggers.length === 1 ? triggers[0] : undefined;
    const source = evidence?.origin === "github-actions" && (!trigger || matrix !== undefined)
        ? { origin: "unavailable", reason: "run-evidence-unavailable" }
        : evidence;
    return { path, job, evidence: (0,_runs_js__WEBPACK_IMPORTED_MODULE_3__/* .observeRun */ .E)({ sha, path, job, ...(trigger ? { trigger } : {}) }, source) };
}
function reviewMigrationEvidence(before, after, groups, sha, evidence, proofs = []) {
    const heads = new Map(after.map((job) => [(0,_config_js__WEBPACK_IMPORTED_MODULE_1__/* .jobKey */ .tv)(job), job]));
    return groups.flatMap(({ evidence: occurrences, ecosystem, identity, workspace, basis, from, to }) => {
        const upgrade = { ecosystem, identity, workspace, basis, from, to };
        const changed = occurrences.filter(({ decision }) => decision.status === "updated");
        const relevant = before.filter((job) => job.checks.length &&
            changed.some(({ head, base }) => related(job, head) || (base !== undefined && related(job, base))));
        const configuration = relevant.flatMap((job) => (0,_config_js__WEBPACK_IMPORTED_MODULE_1__/* .compareVerificationJob */ .en)(job, heads.get((0,_config_js__WEBPACK_IMPORTED_MODULE_1__/* .jobKey */ .tv)(job))));
        const runs = relevant.flatMap((job) => {
            const current = heads.get((0,_config_js__WEBPACK_IMPORTED_MODULE_1__/* .jobKey */ .tv)(job));
            return current?.checks.length ? [jobObservation(current, sha, evidence)] : [];
        });
        const proof = migrationProof(upgrade, sha, proofs);
        return configuration.length || runs.length || proof.status === "verified"
            ? [{ upgrade, configuration, runs, proof }]
            : [];
    });
}
//# sourceMappingURL=review.js.map

/***/ }),

/***/ 68993:
/***/ ((__unused_webpack___webpack_module__, __webpack_exports__, __webpack_require__) => {

/* harmony export */ __webpack_require__.d(__webpack_exports__, {
/* harmony export */   E: () => (/* binding */ observeRun)
/* harmony export */ });
/* harmony import */ var _merge_result_review_refs_js__WEBPACK_IMPORTED_MODULE_0__ = __webpack_require__(14297);

function observeRun(target, evidence) {
    if (!evidence)
        return { status: "unknown", reason: "configuration-only" };
    if (evidence.origin === "unavailable")
        return { status: "unknown", reason: evidence.reason };
    const matches = evidence.runs.filter(({ sha, path, job, trigger, combination, id }) => (0,_merge_result_review_refs_js__WEBPACK_IMPORTED_MODULE_0__/* .immutableCommit */ .K)(sha) &&
        sha === target.sha &&
        path === target.path &&
        job === target.job &&
        trigger === target.trigger &&
        combination === target.combination &&
        /^[1-9]\d*$/u.test(id));
    const [record, duplicate] = matches;
    if (!record)
        return { status: "unknown", reason: "run-not-found" };
    if (duplicate)
        return { status: "unknown", reason: "ambiguous-run" };
    const { id, conclusion } = record;
    const started = record.started && conclusion !== "skipped";
    return { status: "observed", id, started, successful: started && conclusion === "success", conclusion };
}
//# sourceMappingURL=runs.js.map

/***/ }),

/***/ 10545:
/***/ ((__webpack_module__, __webpack_exports__, __webpack_require__) => {

__webpack_require__.a(__webpack_module__, async (__webpack_handle_async_dependencies__, __webpack_async_result__) => { try {
/* harmony export */ __webpack_require__.d(__webpack_exports__, {
/* harmony export */   Hn: () => (/* binding */ commitmentState),
/* harmony export */   IN: () => (/* binding */ supportConstraints),
/* harmony export */   dI: () => (/* binding */ runtimeVersion),
/* harmony export */   jl: () => (/* binding */ readCommitments)
/* harmony export */ });
/* unused harmony exports supportPath, constraintAccepts */
/* harmony import */ var node_fs_promises__WEBPACK_IMPORTED_MODULE_0__ = __webpack_require__(51455);
/* harmony import */ var node_path__WEBPACK_IMPORTED_MODULE_1__ = __webpack_require__(76760);
/* harmony import */ var semver__WEBPACK_IMPORTED_MODULE_2__ = __webpack_require__(62088);
/* harmony import */ var yaml__WEBPACK_IMPORTED_MODULE_3__ = __webpack_require__(38815);
/* harmony import */ var _sdk_js__WEBPACK_IMPORTED_MODULE_4__ = __webpack_require__(11157);
/* harmony import */ var _upgrade_pep440_js__WEBPACK_IMPORTED_MODULE_5__ = __webpack_require__(13367);
/* harmony import */ var _upgrade_completeness_runtimes_js__WEBPACK_IMPORTED_MODULE_6__ = __webpack_require__(30088);
var __webpack_async_dependencies__ = __webpack_handle_async_dependencies__([_sdk_js__WEBPACK_IMPORTED_MODULE_4__]);
_sdk_js__WEBPACK_IMPORTED_MODULE_4__ = (__webpack_async_dependencies__.then ? (await __webpack_async_dependencies__)() : __webpack_async_dependencies__)[0];







const supportPath = ".offing/support-matrix.yml";
function runtimeVersion(value) {
    return /^v?(\d+(?:\.\d+){0,2})(?:\.[x*])?$/iu.exec(value.trim())?.[1];
}
function supportConstraints(occurrences) {
    return occurrences.flatMap(({ ecosystem, source, slot, workspace, location, declared }) => {
        if (source !== "manifest" || ecosystem === "actions" || !/"(?:engines|requires-python|poetry)"\]$/u.test(slot))
            return [];
        return [{ ...location, runtime: ecosystem, workspace, source: "manifest-constraint", value: declared }];
    });
}
async function readCommitments(root) {
    const stat = async (path) => (0,node_fs_promises__WEBPACK_IMPORTED_MODULE_0__.lstat)((0,node_path__WEBPACK_IMPORTED_MODULE_1__.join)(root, path)).catch((error) => {
        if (error.code !== "ENOENT")
            throw error;
        return undefined;
    });
    if (!(await stat(".offing"))?.isDirectory())
        return [];
    const file = await stat(supportPath);
    if (!file?.isFile() || file.size > _sdk_js__WEBPACK_IMPORTED_MODULE_4__/* .DETECTOR_LIMITS */ .cv.maximumFileBytes)
        return [];
    return parseCommitments(await (0,node_fs_promises__WEBPACK_IMPORTED_MODULE_0__.readFile)((0,node_path__WEBPACK_IMPORTED_MODULE_1__.join)(root, supportPath), "utf8"));
}
function workspaceDeclarations(key, value, lines) {
    if (!(0,yaml__WEBPACK_IMPORTED_MODULE_3__/* .isScalar */ .jn)(key) || typeof key.value !== "string" || !(0,yaml__WEBPACK_IMPORTED_MODULE_3__/* .isMap */ .jh)(value))
        return [];
    const workspace = (0,_upgrade_completeness_runtimes_js__WEBPACK_IMPORTED_MODULE_6__/* .workflowWorkspace */ .Bw)(key.value);
    if (!workspace)
        return [];
    return ["node", "python"].flatMap((runtime) => {
        const versions = value.get(runtime, true);
        if (!(0,yaml__WEBPACK_IMPORTED_MODULE_3__/* .isSeq */ .oP)(versions))
            return [];
        return versions.items.flatMap((item) => {
            if (!(0,yaml__WEBPACK_IMPORTED_MODULE_3__/* .isScalar */ .jn)(item) || typeof item.value !== "string")
                return [];
            const version = runtimeVersion(item.value);
            if (!version)
                return [];
            return [
                {
                    runtime,
                    workspace,
                    value: version,
                    source: "explicit-commitment",
                    path: supportPath,
                    line: lines.linePos(item.range?.[0] ?? 0).line,
                },
            ];
        });
    });
}
function parseCommitments(contents) {
    const lines = new yaml__WEBPACK_IMPORTED_MODULE_3__/* .LineCounter */ .HN();
    const document = (0,yaml__WEBPACK_IMPORTED_MODULE_3__/* .parseDocument */ .Tp)(contents, { lineCounter: lines, prettyErrors: false });
    if (document.errors.length || document.get("version") !== 1)
        return [];
    const workspaces = document.get("workspaces", true);
    if (!(0,yaml__WEBPACK_IMPORTED_MODULE_3__/* .isMap */ .jh)(workspaces))
        return [];
    return workspaces.items.flatMap(({ key, value }) => workspaceDeclarations(key, value, lines));
}
function constraintAccepts({ runtime, value }, version) {
    if (runtime === "python")
        return (0,_upgrade_pep440_js__WEBPACK_IMPORTED_MODULE_5__/* .matchesSpecifier */ ._p)(value, version);
    if (semver__WEBPACK_IMPORTED_MODULE_2__.validRange(value) === null || semver__WEBPACK_IMPORTED_MODULE_2__.validRange(version) === null)
        return undefined;
    return semver__WEBPACK_IMPORTED_MODULE_2__.intersects(value, version);
}
function commitmentState(sources, version) {
    const explicit = sources.some((entry) => entry.source === "explicit-commitment" && entry.value === version);
    const compatibility = sources
        .filter(({ source }) => source === "manifest-constraint")
        .map((entry) => constraintAccepts(entry, version));
    if (explicit && compatibility.includes(false))
        return "conflicting";
    if (explicit)
        return "committed";
    if (compatibility.includes(true) && compatibility.includes(false))
        return "conflicting";
    if (compatibility.includes(undefined))
        return "unknown";
    return compatibility.includes(true) ? "allowed-by-manifest" : "undeclared";
}
//# sourceMappingURL=commitments.js.map
__webpack_async_result__();
} catch(e) { __webpack_async_result__(e); } });

/***/ }),

/***/ 7497:
/***/ ((__webpack_module__, __webpack_exports__, __webpack_require__) => {

__webpack_require__.a(__webpack_module__, async (__webpack_handle_async_dependencies__, __webpack_async_result__) => { try {
/* harmony export */ __webpack_require__.d(__webpack_exports__, {
/* harmony export */   t: () => (/* binding */ readCoverage)
/* harmony export */ });
/* harmony import */ var _migration_evidence_review_config_js__WEBPACK_IMPORTED_MODULE_0__ = __webpack_require__(19109);
/* harmony import */ var _migration_evidence_review_runs_js__WEBPACK_IMPORTED_MODULE_3__ = __webpack_require__(68993);
/* harmony import */ var _upgrade_completeness_runtimes_js__WEBPACK_IMPORTED_MODULE_1__ = __webpack_require__(30088);
/* harmony import */ var _commitments_js__WEBPACK_IMPORTED_MODULE_2__ = __webpack_require__(10545);
var __webpack_async_dependencies__ = __webpack_handle_async_dependencies__([_commitments_js__WEBPACK_IMPORTED_MODULE_2__]);
_commitments_js__WEBPACK_IMPORTED_MODULE_2__ = (__webpack_async_dependencies__.then ? (await __webpack_async_dependencies__)() : __webpack_async_dependencies__)[0];




function readBinding(binding) {
    const { job, runtime, input } = binding;
    const workspace = input.owner.workspace;
    const checks = job.checks.filter(({ line, directory, command }) => line >= input.setupLine && (0,_upgrade_completeness_runtimes_js__WEBPACK_IMPORTED_MODULE_1__/* .workflowWorkspace */ .Bw)(directory) === workspace && (0,_migration_evidence_review_config_js__WEBPACK_IMPORTED_MODULE_0__/* .validationRuntime */ .Y_)(command) === runtime);
    if (!checks.length || job.matrix?.length === 0)
        return { rows: [], unknown: [] };
    const restricted = input.owner.restricted ||
        job.conditional ||
        job.advisory ||
        checks.every((check) => check.conditional || check.advisory);
    const coverage = { rows: [], unknown: [] };
    for (const trigger of job.triggers) {
        const limited = restricted || job.filteredTriggers.includes(trigger);
        const configuration = job.matrix === null ? "unknown" : limited ? "conditional" : "configured";
        for (const entry of input.values)
            addCoverage(coverage, binding, trigger, configuration, entry);
    }
    return coverage;
}
function addCoverage(coverage, { job, runtime, input, sha, evidence }, trigger, configuration, entry) {
    const version = entry.expression ? undefined : (0,_commitments_js__WEBPACK_IMPORTED_MODULE_2__/* .runtimeVersion */ .dI)(entry.value);
    const target = { sha, path: job.path, job: job.job, trigger };
    if (version === undefined) {
        coverage.unknown.push({ path: job.path, job: job.job, trigger, reason: "unresolved-matrix-or-version" });
        return;
    }
    const combination = entry.combinations?.length === 1 ? entry.combinations[0] : undefined;
    const observable = configuration === "configured" && (job.matrix === undefined || combination !== undefined);
    const run = (0,_migration_evidence_review_runs_js__WEBPACK_IMPORTED_MODULE_3__/* .observeRun */ .E)({ ...target, ...(combination ? { combination } : {}) }, observable ? evidence : undefined);
    coverage.rows.push({
        runtime,
        workspace: input.owner.workspace,
        version,
        trigger,
        path: job.path,
        line: entry.line,
        job: job.job,
        configuration,
        run,
    });
}
function readCoverage(workflows, jobs, sha, evidence) {
    const byJob = new Map(jobs.map((job) => [(0,_migration_evidence_review_config_js__WEBPACK_IMPORTED_MODULE_0__/* .jobKey */ .tv)(job), job]));
    const unknown = jobs.flatMap(({ path, job, triggers, reusable }) => reusable ? triggers.map((trigger) => ({ path, job, trigger, reason: "reusable-workflow" })) : []);
    const rows = [];
    for (const workflow of workflows) {
        if (!workflow.path.startsWith(".github/workflows/"))
            continue;
        for (const runtime of ["node", "python"]) {
            for (const input of (0,_upgrade_completeness_runtimes_js__WEBPACK_IMPORTED_MODULE_1__/* .workflowRuntimeInputs */ .$X)(workflow, runtime)) {
                const job = byJob.get((0,_migration_evidence_review_config_js__WEBPACK_IMPORTED_MODULE_0__/* .jobKey */ .tv)({ path: workflow.path, job: input.owner.job }));
                if (!job)
                    continue;
                const coverage = readBinding({ job, runtime, input, sha, ...(evidence ? { evidence } : {}) });
                rows.push(...coverage.rows);
                unknown.push(...coverage.unknown);
            }
        }
    }
    return { rows, unknown };
}
//# sourceMappingURL=coverage.js.map
__webpack_async_result__();
} catch(e) { __webpack_async_result__(e); } });

/***/ }),

/***/ 69863:
/***/ ((__webpack_module__, __webpack_exports__, __webpack_require__) => {

__webpack_require__.a(__webpack_module__, async (__webpack_handle_async_dependencies__, __webpack_async_result__) => { try {
/* harmony export */ __webpack_require__.d(__webpack_exports__, {
/* harmony export */   g: () => (/* binding */ reviewSupportCoverage)
/* harmony export */ });
/* harmony import */ var _commitments_js__WEBPACK_IMPORTED_MODULE_0__ = __webpack_require__(10545);
var __webpack_async_dependencies__ = __webpack_handle_async_dependencies__([_commitments_js__WEBPACK_IMPORTED_MODULE_0__]);
_commitments_js__WEBPACK_IMPORTED_MODULE_0__ = (__webpack_async_dependencies__.then ? (await __webpack_async_dependencies__)() : __webpack_async_dependencies__)[0];

function scopeKey({ runtime, workspace, version }) {
    return JSON.stringify([runtime, workspace, version]);
}
function sources(scope, declarations) {
    return declarations.filter(({ runtime, workspace, source, value }) => runtime === scope.runtime &&
        workspace === scope.workspace &&
        (source === "manifest-constraint" || value === scope.version));
}
function evidenceFor(scope, snapshot) {
    const rows = snapshot.coverage.rows.filter((row) => scopeKey(row) === scopeKey(scope));
    const declarations = sources(scope, snapshot.declarations);
    return { rows, declarations, support: (0,_commitments_js__WEBPACK_IMPORTED_MODULE_0__/* .commitmentState */ .Hn)(declarations, scope.version) };
}
function reasonFor(previous, current, wasCovered, uncertain) {
    if (current === "conflicting")
        return "conflicting-sources";
    if (current === "unknown")
        return "coverage-unknown";
    if (wasCovered && previous === "allowed-by-manifest" && current === "undeclared")
        return "scope-reduced";
    if (current === "undeclared")
        return undefined;
    if (uncertain)
        return "coverage-unknown";
    if (wasCovered)
        return "coverage-regression";
    return current === "committed" ? "declared-not-covered" : undefined;
}
function reviewScope(scope, before, after) {
    const prior = evidenceFor(scope, before);
    const current = evidenceFor(scope, after);
    const triggers = new Set(prior.rows.filter((row) => row.configuration === "configured").map(({ trigger }) => trigger));
    if (current.support === "committed" || current.support === "conflicting")
        triggers.add("pull_request");
    return [...triggers].sort().flatMap((trigger) => {
        const covered = current.rows.some((row) => row.trigger === trigger && row.configuration === "configured");
        if (covered && current.support !== "conflicting")
            return [];
        const lost = prior.rows.filter((row) => row.trigger === trigger && row.configuration === "configured");
        const unknown = after.coverage.unknown.some((gap) => gap.trigger === trigger);
        const conditional = current.rows.some((row) => row.trigger === trigger);
        const revisedPolicy = current.declarations.length > 0 &&
            after.declarations.some(({ source, runtime, workspace }) => source === "explicit-commitment" && runtime === scope.runtime && workspace === scope.workspace);
        const reason = !covered &&
            lost.length > 0 &&
            revisedPolicy &&
            prior.support === "committed" &&
            current.support === "allowed-by-manifest"
            ? "scope-reduced"
            : reasonFor(prior.support, current.support, lost.length > 0, unknown || conditional);
        return reason
            ? [
                {
                    ...scope,
                    trigger,
                    reason,
                    support: current.support,
                    before: prior.declarations,
                    after: current.declarations,
                    lost: covered ? [] : lost,
                    retained: current.rows,
                    reviewOptions: reason === "coverage-regression" ? ["restore-tests", "revise-support-scope"] : [],
                },
            ]
            : [];
    });
}
function reviewSupportCoverage(before, after) {
    const scopes = new Map();
    for (const { runtime, workspace, version } of before.coverage.rows)
        scopes.set(scopeKey({ runtime, workspace, version }), { runtime, workspace, version });
    for (const { runtime, workspace, value, source } of after.declarations) {
        if (source !== "explicit-commitment")
            continue;
        const scope = { runtime, workspace, version: value };
        scopes.set(scopeKey(scope), scope);
    }
    return [...scopes]
        .sort(([left], [right]) => (left < right ? -1 : Number(left > right)))
        .flatMap(([, scope]) => reviewScope(scope, before, after));
}
//# sourceMappingURL=review.js.map
__webpack_async_result__();
} catch(e) { __webpack_async_result__(e); } });

/***/ }),

/***/ 57090:
/***/ ((__webpack_module__, __webpack_exports__, __webpack_require__) => {

__webpack_require__.a(__webpack_module__, async (__webpack_handle_async_dependencies__, __webpack_async_result__) => { try {
/* harmony export */ __webpack_require__.d(__webpack_exports__, {
/* harmony export */   bQ: () => (/* binding */ localActionCalls),
/* harmony export */   ne: () => (/* binding */ actionOccurrences),
/* harmony export */   st: () => (/* binding */ workflowSnapshot)
/* harmony export */ });
/* harmony import */ var node_fs_promises__WEBPACK_IMPORTED_MODULE_0__ = __webpack_require__(51455);
/* harmony import */ var node_path__WEBPACK_IMPORTED_MODULE_1__ = __webpack_require__(76760);
/* harmony import */ var yaml__WEBPACK_IMPORTED_MODULE_2__ = __webpack_require__(38815);
/* harmony import */ var _detectors_github_actions_local_js__WEBPACK_IMPORTED_MODULE_3__ = __webpack_require__(53178);
/* harmony import */ var _detectors_github_actions_matrix_js__WEBPACK_IMPORTED_MODULE_4__ = __webpack_require__(86212);
/* harmony import */ var _detectors_github_actions_js__WEBPACK_IMPORTED_MODULE_5__ = __webpack_require__(20952);
/* harmony import */ var _sdk_js__WEBPACK_IMPORTED_MODULE_6__ = __webpack_require__(11157);
var __webpack_async_dependencies__ = __webpack_handle_async_dependencies__([_detectors_github_actions_local_js__WEBPACK_IMPORTED_MODULE_3__, _detectors_github_actions_js__WEBPACK_IMPORTED_MODULE_5__, _sdk_js__WEBPACK_IMPORTED_MODULE_6__]);
([_detectors_github_actions_local_js__WEBPACK_IMPORTED_MODULE_3__, _detectors_github_actions_js__WEBPACK_IMPORTED_MODULE_5__, _sdk_js__WEBPACK_IMPORTED_MODULE_6__] = __webpack_async_dependencies__.then ? (await __webpack_async_dependencies__)() : __webpack_async_dependencies__);







function readUse(context, node, job, step) {
    const scalar = node.get("uses", true);
    if (!(0,yaml__WEBPACK_IMPORTED_MODULE_2__/* .isScalar */ .jn)(scalar) || !scalar.range)
        return [];
    const line = context.lines.linePos(scalar.range[0]).line;
    if (typeof scalar.value !== "string")
        return [];
    const ref = context.refs.get(line) ?? (0,_detectors_github_actions_js__WEBPACK_IMPORTED_MODULE_5__/* .parseActionReferences */ .I5)(`uses: ${scalar.value}`)[0];
    if (!ref)
        return [];
    const target = scalar.value.slice(0, scalar.value.lastIndexOf("@"));
    const [owner, repo, ...folder] = target.split("/");
    if (!owner || !repo || !/^[\w.-]+\/[\w.-]+$/.test(`${owner}/${repo}`))
        return [];
    const identity = [owner.toLowerCase(), repo.toLowerCase(), ...folder].join("/");
    const { path, via } = context.file;
    const composite = !path.startsWith(".github/workflows/");
    return [
        {
            ecosystem: "actions",
            identity,
            workspace: ".",
            slot: JSON.stringify([path, job, step]),
            job,
            location: { path, line },
            declared: ref.ref,
            source: composite ? "composite" : "workflow",
            ...(ref.comment?.trim() === "# offing: upgrade-exception" ? { exception: "explicit-exception" } : {}),
            ...(via ? { via } : {}),
        },
    ];
}
function stepKey(step) {
    const id = step.get("id");
    if (typeof id === "string")
        return `id:${id}`;
    const name = step.get("name");
    return typeof name === "string" ? `name:${name}` : "anonymous";
}
function actionOccurrences(file) {
    const lines = new yaml__WEBPACK_IMPORTED_MODULE_2__/* .LineCounter */ .HN();
    const document = (0,yaml__WEBPACK_IMPORTED_MODULE_2__/* .parseDocument */ .Tp)(file.contents, { lineCounter: lines, prettyErrors: false });
    if (document.errors.length || !(0,yaml__WEBPACK_IMPORTED_MODULE_2__/* .isMap */ .jh)(document.contents))
        return [];
    const refs = new Map((0,_detectors_github_actions_js__WEBPACK_IMPORTED_MODULE_5__/* .parseActionReferences */ .I5)(file.contents).map((ref) => [ref.line, ref]));
    const context = { file, lines, refs };
    return (0,_detectors_github_actions_matrix_js__WEBPACK_IMPORTED_MODULE_4__/* .jobEntries */ .IN)(document.contents).flatMap(({ key, value }) => {
        if (!(0,yaml__WEBPACK_IMPORTED_MODULE_2__/* .isMap */ .jh)(value))
            return [];
        const job = (0,yaml__WEBPACK_IMPORTED_MODULE_2__/* .isScalar */ .jn)(key) ? String(key.value) : node_path__WEBPACK_IMPORTED_MODULE_1__.posix.dirname(file.path);
        const steps = value.get("steps", true);
        return [
            ...readUse(context, value, job, "reusable-workflow"),
            ...((0,yaml__WEBPACK_IMPORTED_MODULE_2__/* .isSeq */ .oP)(steps)
                ? steps.items.flatMap((step) => ((0,yaml__WEBPACK_IMPORTED_MODULE_2__/* .isMap */ .jh)(step) ? readUse(context, step, job, stepKey(step)) : []))
                : []),
        ];
    });
}
async function workflowSnapshot(root) {
    // Git archives can contain symlinks. Only traverse real workflow directories inside the extracted tree.
    for (const name of [".github", ".github/workflows"]) {
        const info = await (0,node_fs_promises__WEBPACK_IMPORTED_MODULE_0__.lstat)((0,node_path__WEBPACK_IMPORTED_MODULE_1__.join)(root, name)).catch((error) => {
            if (error.code !== "ENOENT")
                throw error;
            return undefined;
        });
        if (!info?.isDirectory())
            return [];
    }
    const files = await (0,_detectors_github_actions_js__WEBPACK_IMPORTED_MODULE_5__/* .findWorkflowFiles */ .Sh)(root);
    const sizes = await Promise.all(files.map(async (file) => (await (0,node_fs_promises__WEBPACK_IMPORTED_MODULE_0__.lstat)(file)).size));
    const workflows = files.filter((_, index) => (sizes[index] ?? Infinity) <= _sdk_js__WEBPACK_IMPORTED_MODULE_6__/* .DETECTOR_LIMITS */ .cv.maximumFileBytes);
    const local = await (0,_detectors_github_actions_local_js__WEBPACK_IMPORTED_MODULE_3__/* .followLocalReferences */ .z)(root, workflows);
    return local.files.map((file) => {
        const via = local.chains.get(file.path);
        return via ? { ...file, via } : file;
    });
}
/** Resolve local targets using repository-relative POSIX paths and the same action.yml preference as the traversal. */
function localActionCalls(file, available) {
    const document = (0,yaml__WEBPACK_IMPORTED_MODULE_2__/* .parseDocument */ .Tp)(file.contents, { prettyErrors: false });
    if (document.errors.length || !(0,yaml__WEBPACK_IMPORTED_MODULE_2__/* .isMap */ .jh)(document.contents))
        return [];
    return (0,_detectors_github_actions_matrix_js__WEBPACK_IMPORTED_MODULE_4__/* .jobEntries */ .IN)(document.contents).flatMap(({ value }) => {
        if (!(0,yaml__WEBPACK_IMPORTED_MODULE_2__/* .isMap */ .jh)(value))
            return [];
        const sequence = value.get("steps", true);
        const steps = (0,yaml__WEBPACK_IMPORTED_MODULE_2__/* .isSeq */ .oP)(sequence) ? sequence.items : [];
        return [value, ...steps].flatMap((step) => localCall(step, available));
    });
}
function localCall(step, available) {
    const ref = (0,yaml__WEBPACK_IMPORTED_MODULE_2__/* .isMap */ .jh)(step) ? step.get("uses") : undefined;
    if (typeof ref !== "string" || !/^[.$]\//.test(ref))
        return [];
    const name = node_path__WEBPACK_IMPORTED_MODULE_1__.posix.normalize(ref.slice(2));
    const candidates = /\.ya?ml$/i.test(name)
        ? [name]
        : ["action.yml", "action.yaml"].map((file) => node_path__WEBPACK_IMPORTED_MODULE_1__.posix.join(name, file));
    const path = candidates.find((candidate) => available.has(candidate));
    return path ? [{ path, ref }] : [];
}
//# sourceMappingURL=actions.js.map
__webpack_async_result__();
} catch(e) { __webpack_async_result__(e); } });

/***/ }),

/***/ 18435:
/***/ ((__webpack_module__, __webpack_exports__, __webpack_require__) => {

__webpack_require__.a(__webpack_module__, async (__webpack_handle_async_dependencies__, __webpack_async_result__) => { try {
/* harmony export */ __webpack_require__.d(__webpack_exports__, {
/* harmony export */   F: () => (/* binding */ runtimeOccurrences)
/* harmony export */ });
/* harmony import */ var node_fs_promises__WEBPACK_IMPORTED_MODULE_0__ = __webpack_require__(51455);
/* harmony import */ var node_path__WEBPACK_IMPORTED_MODULE_1__ = __webpack_require__(76760);
/* harmony import */ var _detectors_npm_manifest_js__WEBPACK_IMPORTED_MODULE_7__ = __webpack_require__(69182);
/* harmony import */ var _detectors_python_parse_pyproject_js__WEBPACK_IMPORTED_MODULE_2__ = __webpack_require__(32190);
/* harmony import */ var _detectors_python_shared_js__WEBPACK_IMPORTED_MODULE_3__ = __webpack_require__(42931);
/* harmony import */ var _sdk_js__WEBPACK_IMPORTED_MODULE_4__ = __webpack_require__(11157);
/* harmony import */ var _workspaces_js__WEBPACK_IMPORTED_MODULE_5__ = __webpack_require__(3935);
/* harmony import */ var _runtimes_js__WEBPACK_IMPORTED_MODULE_6__ = __webpack_require__(30088);
var __webpack_async_dependencies__ = __webpack_handle_async_dependencies__([_sdk_js__WEBPACK_IMPORTED_MODULE_4__]);
_sdk_js__WEBPACK_IMPORTED_MODULE_4__ = (__webpack_async_dependencies__.then ? (await __webpack_async_dependencies__)() : __webpack_async_dependencies__)[0];








async function fileText(root, path) {
    const full = (0,node_path__WEBPACK_IMPORTED_MODULE_1__.join)(root, path);
    const info = await (0,node_fs_promises__WEBPACK_IMPORTED_MODULE_0__.lstat)(full).catch((error) => {
        if (error.code !== "ENOENT")
            throw error;
        return undefined;
    });
    return info?.isFile() && info.size <= _sdk_js__WEBPACK_IMPORTED_MODULE_4__/* .DETECTOR_LIMITS */ .cv.maximumFileBytes ? (0,node_fs_promises__WEBPACK_IMPORTED_MODULE_0__.readFile)(full, "utf8") : undefined;
}
function nodeDeclarations(contents) {
    let manifest;
    try {
        manifest = (0,_detectors_npm_manifest_js__WEBPACK_IMPORTED_MODULE_7__/* .parsePackageManifest */ .Zi)(contents);
    }
    catch (error) {
        if (error instanceof SyntaxError)
            return [];
        throw error;
    }
    return ["engines", "volta"].flatMap((key) => {
        const value = manifest[key]?.node;
        return typeof value === "string" ? [{ key, value, line: (0,_detectors_npm_manifest_js__WEBPACK_IMPORTED_MODULE_7__/* .declarationLine */ .Bi)(contents, key, "node") }] : [];
    });
}
function pythonDeclarations(path, contents) {
    const document = (0,_detectors_python_shared_js__WEBPACK_IMPORTED_MODULE_3__/* .parseTomlDocument */ .d2)(contents);
    if (!document)
        return [];
    return (0,_detectors_python_parse_pyproject_js__WEBPACK_IMPORTED_MODULE_2__/* .collectPyprojectRuntime */ .n)(path, contents, document)
        .filter(({ kind }) => kind === "compatibility range")
        .map(({ value, line }) => ({
        key: /^\s*python\s*=/.test(contents.split(/\r?\n/)[line - 1] ?? "") ? "poetry" : "requires-python",
        line,
        value,
    }));
}
function pinDeclaration(contents) {
    const lines = contents.split(/\r?\n/);
    const index = lines.findIndex((line) => line.trim() && !line.trimStart().startsWith("#"));
    const value = lines[index]?.trim();
    return value ? [{ key: "version", line: index + 1, value }] : [];
}
function declarations(path, contents) {
    switch (node_path__WEBPACK_IMPORTED_MODULE_1__.posix.basename(path)) {
        case "package.json":
            return nodeDeclarations(contents);
        case "pyproject.toml":
            return pythonDeclarations(path, contents);
        default:
            return pinDeclaration(contents);
    }
}
async function manifests(root, directories, runtime) {
    const filenames = runtime === "node" ? ["package.json", ".nvmrc", ".node-version"] : ["pyproject.toml", ".python-version"];
    const scopes = await Promise.all([".", ...directories].map(async (workspace) => {
        const files = await Promise.all(filenames.map(async (filename) => {
            const path = node_path__WEBPACK_IMPORTED_MODULE_1__.posix.join(workspace, filename);
            const contents = await fileText(root, path);
            if (contents === undefined)
                return [];
            return declarations(path, contents).map(({ key, line, value }) => ({
                ecosystem: runtime,
                identity: runtime,
                workspace,
                slot: JSON.stringify([path, key]),
                source: "manifest",
                location: { path, line },
                ...(0,_runtimes_js__WEBPACK_IMPORTED_MODULE_6__/* .runtimeRef */ .C4)(value),
            }));
        }));
        return files.flat();
    }));
    return scopes.flat();
}
async function runtimeOccurrences(root, workflows) {
    // Workspace discovery reads its own configuration. Reject symlinked root configs before using that reader.
    const nodeConfig = await realConfigs(root, ["package.json", "pnpm-workspace.yaml", "lerna.json"]);
    const pythonConfig = await realConfigs(root, ["pyproject.toml"]);
    const [node, python] = await Promise.all([
        nodeConfig ? (0,_workspaces_js__WEBPACK_IMPORTED_MODULE_5__.discoverNpmWorkspaces)(root) : [],
        pythonConfig ? (0,_workspaces_js__WEBPACK_IMPORTED_MODULE_5__/* .discoverPythonWorkspaces */ .o8)(root) : [],
    ]);
    return [
        ...(await manifests(root, node, "node")),
        ...(await manifests(root, python, "python")),
        ...workflows.flatMap((file) => [
            ...(0,_runtimes_js__WEBPACK_IMPORTED_MODULE_6__/* .workflowRuntimeOccurrences */ .iN)(file, "node"),
            ...(0,_runtimes_js__WEBPACK_IMPORTED_MODULE_6__/* .workflowRuntimeOccurrences */ .iN)(file, "python"),
        ]),
    ];
}
async function realConfigs(root, files) {
    for (const file of files) {
        const info = await (0,node_fs_promises__WEBPACK_IMPORTED_MODULE_0__.lstat)((0,node_path__WEBPACK_IMPORTED_MODULE_1__.join)(root, file)).catch((error) => {
            if (error.code !== "ENOENT")
                throw error;
            return undefined;
        });
        if (info?.isSymbolicLink())
            return false;
    }
    return true;
}
//# sourceMappingURL=runtimes.js.map
__webpack_async_result__();
} catch(e) { __webpack_async_result__(e); } });

/***/ }),

/***/ 71061:
/***/ ((__webpack_module__, __webpack_exports__, __webpack_require__) => {

__webpack_require__.a(__webpack_module__, async (__webpack_handle_async_dependencies__, __webpack_async_result__) => { try {
/* harmony export */ __webpack_require__.d(__webpack_exports__, {
/* harmony export */   G: () => (/* binding */ reviewVerification),
/* harmony export */   q: () => (/* binding */ verificationSnapshot)
/* harmony export */ });
/* harmony import */ var _migration_evidence_review_config_js__WEBPACK_IMPORTED_MODULE_0__ = __webpack_require__(19109);
/* harmony import */ var _migration_evidence_review_review_js__WEBPACK_IMPORTED_MODULE_1__ = __webpack_require__(53447);
/* harmony import */ var _support_matrix_verification_commitments_js__WEBPACK_IMPORTED_MODULE_2__ = __webpack_require__(10545);
/* harmony import */ var _support_matrix_verification_coverage_js__WEBPACK_IMPORTED_MODULE_3__ = __webpack_require__(7497);
/* harmony import */ var _support_matrix_verification_review_js__WEBPACK_IMPORTED_MODULE_4__ = __webpack_require__(69863);
var __webpack_async_dependencies__ = __webpack_handle_async_dependencies__([_support_matrix_verification_commitments_js__WEBPACK_IMPORTED_MODULE_2__, _support_matrix_verification_coverage_js__WEBPACK_IMPORTED_MODULE_3__, _support_matrix_verification_review_js__WEBPACK_IMPORTED_MODULE_4__]);
([_support_matrix_verification_commitments_js__WEBPACK_IMPORTED_MODULE_2__, _support_matrix_verification_coverage_js__WEBPACK_IMPORTED_MODULE_3__, _support_matrix_verification_review_js__WEBPACK_IMPORTED_MODULE_4__] = __webpack_async_dependencies__.then ? (await __webpack_async_dependencies__)() : __webpack_async_dependencies__);





async function verificationSnapshot(root, workflows, occurrences) {
    return {
        workflows,
        jobs: workflows.flatMap(_migration_evidence_review_config_js__WEBPACK_IMPORTED_MODULE_0__/* .verificationJobs */ .SX),
        declarations: [...(0,_support_matrix_verification_commitments_js__WEBPACK_IMPORTED_MODULE_2__/* .supportConstraints */ .IN)(occurrences), ...(await (0,_support_matrix_verification_commitments_js__WEBPACK_IMPORTED_MODULE_2__/* .readCommitments */ .jl)(root))],
    };
}
function reviewVerification({ base, head, before, after, groups, runEvidence }) {
    const migration = (0,_migration_evidence_review_review_js__WEBPACK_IMPORTED_MODULE_1__/* .reviewMigrationEvidence */ .Y)(before.jobs, after.jobs, groups, head, runEvidence);
    const support = (0,_support_matrix_verification_review_js__WEBPACK_IMPORTED_MODULE_4__/* .reviewSupportCoverage */ .g)({ declarations: before.declarations, coverage: (0,_support_matrix_verification_coverage_js__WEBPACK_IMPORTED_MODULE_3__/* .readCoverage */ .t)(before.workflows, before.jobs, base) }, { declarations: after.declarations, coverage: (0,_support_matrix_verification_coverage_js__WEBPACK_IMPORTED_MODULE_3__/* .readCoverage */ .t)(after.workflows, after.jobs, head, runEvidence) });
    return migration.length || support.length ? { verification: { base, head, migration, support } } : {};
}
//# sourceMappingURL=verification.js.map
__webpack_async_result__();
} catch(e) { __webpack_async_result__(e); } });

/***/ }),

/***/ 14065:
/***/ ((__webpack_module__, __webpack_exports__, __webpack_require__) => {

__webpack_require__.a(__webpack_module__, async (__webpack_handle_async_dependencies__, __webpack_async_result__) => { try {
/* harmony export */ __webpack_require__.d(__webpack_exports__, {
/* harmony export */   BT: () => (/* binding */ inspectUpgradeRefs)
/* harmony export */ });
/* unused harmony exports actionsLock, renderUpgradeReview */
/* harmony import */ var node_fs_promises__WEBPACK_IMPORTED_MODULE_0__ = __webpack_require__(51455);
/* harmony import */ var node_os__WEBPACK_IMPORTED_MODULE_1__ = __webpack_require__(48161);
/* harmony import */ var node_path__WEBPACK_IMPORTED_MODULE_2__ = __webpack_require__(76760);
/* harmony import */ var _actions_lockfile_compare_js__WEBPACK_IMPORTED_MODULE_13__ = __webpack_require__(85134);
/* harmony import */ var _actions_lockfile_reader_js__WEBPACK_IMPORTED_MODULE_3__ = __webpack_require__(43098);
/* harmony import */ var _ci_gate_snapshot_js__WEBPACK_IMPORTED_MODULE_4__ = __webpack_require__(52832);
/* harmony import */ var _diff_js__WEBPACK_IMPORTED_MODULE_5__ = __webpack_require__(82114);
/* harmony import */ var _merge_result_review_review_js__WEBPACK_IMPORTED_MODULE_6__ = __webpack_require__(76871);
/* harmony import */ var _merge_result_review_trees_js__WEBPACK_IMPORTED_MODULE_7__ = __webpack_require__(62118);
/* harmony import */ var _workflow_version_consistency_collect_js__WEBPACK_IMPORTED_MODULE_8__ = __webpack_require__(11633);
/* harmony import */ var _workflow_version_consistency_evidence_js__WEBPACK_IMPORTED_MODULE_14__ = __webpack_require__(21248);
/* harmony import */ var _actions_js__WEBPACK_IMPORTED_MODULE_9__ = __webpack_require__(57090);
/* harmony import */ var _providers_runtimes_js__WEBPACK_IMPORTED_MODULE_10__ = __webpack_require__(18435);
/* harmony import */ var _providers_verification_js__WEBPACK_IMPORTED_MODULE_11__ = __webpack_require__(71061);
/* harmony import */ var _review_js__WEBPACK_IMPORTED_MODULE_12__ = __webpack_require__(26781);
var __webpack_async_dependencies__ = __webpack_handle_async_dependencies__([_ci_gate_snapshot_js__WEBPACK_IMPORTED_MODULE_4__, _diff_js__WEBPACK_IMPORTED_MODULE_5__, _merge_result_review_review_js__WEBPACK_IMPORTED_MODULE_6__, _merge_result_review_trees_js__WEBPACK_IMPORTED_MODULE_7__, _workflow_version_consistency_collect_js__WEBPACK_IMPORTED_MODULE_8__, _actions_js__WEBPACK_IMPORTED_MODULE_9__, _providers_runtimes_js__WEBPACK_IMPORTED_MODULE_10__, _providers_verification_js__WEBPACK_IMPORTED_MODULE_11__]);
([_ci_gate_snapshot_js__WEBPACK_IMPORTED_MODULE_4__, _diff_js__WEBPACK_IMPORTED_MODULE_5__, _merge_result_review_review_js__WEBPACK_IMPORTED_MODULE_6__, _merge_result_review_trees_js__WEBPACK_IMPORTED_MODULE_7__, _workflow_version_consistency_collect_js__WEBPACK_IMPORTED_MODULE_8__, _actions_js__WEBPACK_IMPORTED_MODULE_9__, _providers_runtimes_js__WEBPACK_IMPORTED_MODULE_10__, _providers_verification_js__WEBPACK_IMPORTED_MODULE_11__] = __webpack_async_dependencies__.then ? (await __webpack_async_dependencies__)() : __webpack_async_dependencies__);















async function actionsLock(root) {
    for (const relative of [".github", ".github/workflows", _actions_lockfile_reader_js__WEBPACK_IMPORTED_MODULE_3__/* .lockfilePath */ .VV]) {
        const stat = await (0,node_fs_promises__WEBPACK_IMPORTED_MODULE_0__.lstat)((0,node_path__WEBPACK_IMPORTED_MODULE_2__.join)(root, relative)).catch((error) => {
            if (error.code !== "ENOENT" && error.code !== "ENOTDIR")
                throw error;
            return undefined;
        });
        if (!stat || stat.isSymbolicLink())
            return (0,_actions_lockfile_reader_js__WEBPACK_IMPORTED_MODULE_3__/* .parseActionsLockfile */ .qt)(undefined);
        if (relative === _actions_lockfile_reader_js__WEBPACK_IMPORTED_MODULE_3__/* .lockfilePath */ .VV && (!stat.isFile() || stat.size > 2 * 1024 * 1024))
            return { status: "invalid" };
    }
    return (0,_actions_lockfile_reader_js__WEBPACK_IMPORTED_MODULE_3__/* .parseActionsLockfile */ .qt)(await (0,node_fs_promises__WEBPACK_IMPORTED_MODULE_0__.readFile)((0,node_path__WEBPACK_IMPORTED_MODULE_2__.join)(root, _actions_lockfile_reader_js__WEBPACK_IMPORTED_MODULE_3__/* .lockfilePath */ .VV), "utf8"));
}
async function readSnapshot(repository, sha, providers) {
    const root = await (0,node_fs_promises__WEBPACK_IMPORTED_MODULE_0__.mkdtemp)((0,node_path__WEBPACK_IMPORTED_MODULE_2__.join)((0,node_os__WEBPACK_IMPORTED_MODULE_1__.tmpdir)(), "offing-upgrade-tree-"));
    try {
        (0,_diff_js__WEBPACK_IMPORTED_MODULE_5__/* .exportRef */ .WM)(repository, sha, root);
        const [workflows, lock] = await Promise.all([(0,_actions_js__WEBPACK_IMPORTED_MODULE_9__/* .workflowSnapshot */ .st)(root), actionsLock(root)]);
        const extra = await Promise.all(providers.map((provider) => provider(root, workflows)));
        const occurrences = [...(0,_workflow_version_consistency_collect_js__WEBPACK_IMPORTED_MODULE_8__/* .collectWorkflowRefs */ .S)(workflows, lock), ...extra.flat()];
        return { occurrences, lock: lock.status, verification: await (0,_providers_verification_js__WEBPACK_IMPORTED_MODULE_11__/* .verificationSnapshot */ .q)(root, workflows, occurrences) };
    }
    finally {
        await (0,node_fs_promises__WEBPACK_IMPORTED_MODULE_0__.rm)(root, { force: true, recursive: true });
    }
}
async function inspectUpgradeRefs(options) {
    const { root, providers = [_providers_runtimes_js__WEBPACK_IMPORTED_MODULE_10__/* .runtimeOccurrences */ .F] } = options;
    const directory = await (0,node_fs_promises__WEBPACK_IMPORTED_MODULE_0__.mkdtemp)((0,node_path__WEBPACK_IMPORTED_MODULE_2__.join)((0,node_os__WEBPACK_IMPORTED_MODULE_1__.tmpdir)(), "offing-upgrade-review-"));
    try {
        const repository = await (0,_ci_gate_snapshot_js__WEBPACK_IMPORTED_MODULE_4__/* .ciSnapshotRepository */ .f)(root, directory);
        const snapshots = new Map();
        const read = (sha) => {
            const known = snapshots.get(sha);
            if (known)
                return known;
            const snapshot = readSnapshot(repository, sha, providers);
            snapshots.set(sha, snapshot);
            return snapshot;
        };
        return await inspectSnapshots(options, read);
    }
    finally {
        await (0,node_fs_promises__WEBPACK_IMPORTED_MODULE_0__.rm)(directory, { force: true, recursive: true });
    }
}
function verificationRunInput(merge, runEvidence) {
    if (runEvidence)
        return { runEvidence };
    if (merge?.kind === "pull-request" && merge.fork) {
        return { runEvidence: { origin: "unavailable", reason: "fork-evidence-unavailable" } };
    }
    return {};
}
async function inspectSnapshots({ root, base, head, merge, onExceptions, runEvidence }, read) {
    const [before, after] = await Promise.all([read(base), read(head)]);
    const groups = (0,_review_js__WEBPACK_IMPORTED_MODULE_12__/* .reviewUpgrades */ .g)(before.occurrences, after.occurrences);
    const result = merge
        ? await (0,_merge_result_review_review_js__WEBPACK_IMPORTED_MODULE_6__/* .reviewMergeResult */ .y)((0,_merge_result_review_trees_js__WEBPACK_IMPORTED_MODULE_7__/* .verifyResultTree */ .XX)(root, merge), async (sha) => (await read(sha)).occurrences)
        : undefined;
    const comparison = result?.status === "reviewed"
        ? {
            base: result.refs.destination,
            head: result.refs.result,
            groups: result.groups,
        }
        : { base, head, groups };
    const [prior, current] = await Promise.all([read(comparison.base), read(comparison.head)]);
    onExceptions?.(current.occurrences.filter(({ exception }) => exception !== undefined));
    return {
        schemaVersion: "offing.upgrade-review.v1",
        base,
        head,
        groups,
        unmatched: (0,_review_js__WEBPACK_IMPORTED_MODULE_12__/* .unmatchedEvidence */ .F)(before.occurrences, after.occurrences, groups),
        lockfile: {
            base: before.lock,
            head: after.lock,
            changes: (0,_actions_lockfile_compare_js__WEBPACK_IMPORTED_MODULE_13__/* .compareActionLocks */ .W)(before.occurrences, after.occurrences, { base: before.lock, head: after.lock }),
        },
        consistency: (0,_workflow_version_consistency_evidence_js__WEBPACK_IMPORTED_MODULE_14__/* .workflowConsistencyEvidence */ .Z)(before.occurrences, after.occurrences, groups),
        ...(0,_providers_verification_js__WEBPACK_IMPORTED_MODULE_11__/* .reviewVerification */ .G)({
            ...comparison,
            before: prior.verification,
            after: current.verification,
            ...verificationRunInput(merge, runEvidence),
        }),
        ...(result ? { merge: result } : {}),
    };
}
function evidenceText(head) {
    const { location, declared } = head;
    return `${location.path}:${location.line} (${declared})`;
}
function verificationText(report) {
    const data = report.verification;
    if (!data)
        return [];
    const lines = ["", "## Verification evidence"];
    for (const row of data.support) {
        lines.push("- " +
            row.runtime +
            " " +
            row.version +
            " (" +
            row.workspace +
            ", " +
            row.trigger +
            "): " +
            row.reason +
            " [" +
            row.support +
            "]");
        for (const item of row.retained)
            lines.push("  - " + item.trigger + ": " + item.configuration + " · " + item.path + ":" + item.line);
        if (row.reviewOptions.length)
            lines.push("  - Review options: restore tests or revise the declared support scope.");
    }
    for (const row of data.migration) {
        for (const change of row.configuration)
            lines.push("- " +
                row.upgrade.identity +
                ": " +
                change.reason +
                " · " +
                change.path +
                ":" +
                change.line +
                " (" +
                change.job +
                ")");
        if (row.proof.status === "verified")
            lines.push("- Verified migration proof " + row.proof.id + " · " + row.proof.verdict);
        for (const { evidence, path, job } of row.runs)
            lines.push("- " + path + " (" + job + "): " + (evidence.status === "unknown" ? evidence.reason : evidence.conclusion));
    }
    return lines;
}
function renderUpgradeReview(report) {
    const lines = ["## Upgrade review"];
    for (const group of report.groups) {
        lines.push("", `- ${group.identity} (${group.workspace}): ${group.from} → ${group.to} · ${group.updated}/${group.total} updated, ${group.remaining} remaining, ${group.unresolved} unresolved`);
        for (const entry of group.evidence) {
            if (entry.decision.status === "updated")
                continue;
            lines.push(`  - ${entry.decision.status}: ${evidenceText(entry.head)} [${entry.decision.reason}]`);
        }
    }
    if (!report.groups.length)
        lines.push("", "No comparable ref transitions.");
    for (const entry of report.unmatched)
        lines.push(`- unresolved: ${evidenceText(entry.head)} [${entry.decision.reason}]`);
    for (const lock of report.lockfile.changes)
        lines.push(`- Lockfile ${lock.kind}: ${lock.workflow} ${lock.pin}`);
    for (const item of report.consistency)
        lines.push(`- Workflow consistency (${item.kind}): ${evidenceText(item.occurrence)}`);
    if (report.merge?.status === "unknown")
        lines.push(`- Merge result unknown: ${report.merge.reason}`);
    if (report.merge?.status === "reviewed") {
        lines.push(`- Merge result ${report.merge.refs.result} (${report.merge.attribution})`);
        for (const item of report.merge.destinationOnly)
            lines.push(`  - Destination-only: ${evidenceText(item)}`);
        for (const group of report.merge.groups) {
            lines.push(`  - ${group.identity}: ${group.updated}/${group.total} updated, ${group.remaining} remaining, ${group.unresolved} unresolved`);
        }
    }
    return [...lines, ...verificationText(report)].join("\n");
}
//# sourceMappingURL=render.js.map
__webpack_async_result__();
} catch(e) { __webpack_async_result__(e); } });

/***/ }),

/***/ 26781:
/***/ ((__unused_webpack___webpack_module__, __webpack_exports__, __webpack_require__) => {

/* harmony export */ __webpack_require__.d(__webpack_exports__, {
/* harmony export */   F: () => (/* binding */ unmatchedEvidence),
/* harmony export */   g: () => (/* binding */ reviewUpgrades)
/* harmony export */ });
/* harmony import */ var _scope_js__WEBPACK_IMPORTED_MODULE_0__ = __webpack_require__(67897);

function order(left, right) {
    return left < right ? -1 : Number(left > right);
}
function slots(input) {
    const values = new Map();
    for (const occurrence of input) {
        const key = JSON.stringify([(0,_scope_js__WEBPACK_IMPORTED_MODULE_0__/* .scopeKey */ .OD)(occurrence), occurrence.slot]);
        const existing = values.get(key);
        if (existing)
            existing.push(occurrence);
        else
            values.set(key, [occurrence]);
    }
    return values;
}
function matches(before, after) {
    const base = slots(before);
    const result = Array.from(slots(after), ([key, heads]) => {
        const previous = base.get(key) ?? [];
        const ambiguous = previous.length > 1 || heads.length > 1;
        return heads.map((head) => ({ head, base: ambiguous ? undefined : previous[0], ambiguous }));
    }).flat();
    return result.sort((left, right) => order(left.head.location.path, right.head.location.path) ||
        left.head.location.line - right.head.location.line ||
        order(left.head.slot, right.head.slot) ||
        order(left.head.declared, right.head.declared));
}
function transition({ head, base }) {
    if (!base || base.exception || base.unresolved || head.exception || head.unresolved)
        return undefined;
    const { ecosystem, identity, workspace } = head;
    const basis = ecosystem === "actions" && base.declared !== head.declared ? "declared" : "effective";
    const from = basis === "declared" ? base.declared : base.effective;
    const to = basis === "declared" ? head.declared : head.effective;
    if (!from || !to || from === to)
        return undefined;
    return { ecosystem, identity, workspace, basis, from, to };
}
function groupEvidence(group, candidates) {
    const evidence = [];
    const counts = { updated: 0, remaining: 0, unresolved: 0 };
    for (const { head, base, ambiguous } of candidates) {
        const decision = (0,_scope_js__WEBPACK_IMPORTED_MODULE_0__/* .scopeDecision */ .Fw)(group, base, head, ambiguous);
        if (decision.status === "excluded")
            continue;
        counts[decision.status] += 1;
        evidence.push({ decision, head, ...(base ? { base } : {}) });
    }
    return { ...group, ...counts, total: evidence.length, evidence };
}
function reviewUpgrades(before, after) {
    const byScope = new Map();
    for (const match of matches(before, after)) {
        const key = (0,_scope_js__WEBPACK_IMPORTED_MODULE_0__/* .scopeKey */ .OD)(match.head);
        const group = byScope.get(key);
        if (group)
            group.push(match);
        else
            byScope.set(key, [match]);
    }
    const groups = [];
    for (const [, candidates] of [...byScope].sort(([left], [right]) => order(left, right))) {
        const transitions = new Map();
        for (const candidate of candidates) {
            const group = transition(candidate);
            if (group)
                transitions.set(JSON.stringify([group.basis, group.from, group.to]), group);
        }
        for (const [, group] of [...transitions].sort(([left], [right]) => order(left, right))) {
            groups.push(groupEvidence(group, candidates));
        }
    }
    return groups;
}
function unmatchedEvidence(before, after, groups) {
    const covered = new Set(groups.flatMap((group) => group.evidence.map(({ head }) => head)));
    const previous = new Set(before.map(({ location, ...entry }) => JSON.stringify([location.path, entry.slot, entry.declared])));
    return matches(before, after).flatMap(({ head, base, ambiguous }) => {
        if (head.exception || covered.has(head))
            return [];
        if (previous.has(JSON.stringify([head.location.path, head.slot, head.declared])))
            return [];
        const reason = ambiguous ? "ambiguous-match" : (head.unresolved ?? base?.unresolved);
        if (!reason)
            return [];
        return [{ head, decision: { status: "unresolved", reason }, ...(base ? { base } : {}) }];
    });
}
//# sourceMappingURL=review.js.map

/***/ }),

/***/ 30088:
/***/ ((__unused_webpack___webpack_module__, __webpack_exports__, __webpack_require__) => {

/* harmony export */ __webpack_require__.d(__webpack_exports__, {
/* harmony export */   $X: () => (/* binding */ workflowRuntimeInputs),
/* harmony export */   Bw: () => (/* binding */ workflowWorkspace),
/* harmony export */   C4: () => (/* binding */ runtimeRef),
/* harmony export */   iN: () => (/* binding */ workflowRuntimeOccurrences)
/* harmony export */ });
/* harmony import */ var node_path__WEBPACK_IMPORTED_MODULE_0__ = __webpack_require__(76760);
/* harmony import */ var yaml__WEBPACK_IMPORTED_MODULE_1__ = __webpack_require__(38815);
/* harmony import */ var _detectors_github_actions_matrix_js__WEBPACK_IMPORTED_MODULE_2__ = __webpack_require__(86212);
/* harmony import */ var _detectors_github_actions_node_js__WEBPACK_IMPORTED_MODULE_3__ = __webpack_require__(40769);




/** Preserve precision: 22 and 22.0 select different release lines. */
function literal(value) {
    const match = /^(?:v|==)?(\d+(?:\.\d+){0,2})$/i.exec(value.trim());
    return match?.[1]
        ?.split(".")
        .map((part) => part.replace(/^0+(?=\d)/, ""))
        .join(".");
}
function runtimeRef(value) {
    const effective = literal(value);
    if (effective !== undefined)
        return { declared: value, effective };
    return { declared: value, unresolved: value.includes("${{") ? "expression" : "range" };
}
function workflowWorkspace(value) {
    if (typeof value !== "string" || !/^[\w./-]+$/.test(value))
        return undefined;
    const path = node_path__WEBPACK_IMPORTED_MODULE_0__.posix.normalize(value).replace(/\/$/, "") || ".";
    return path.startsWith("/") || path === ".." || path.startsWith("../") ? undefined : path;
}
function defaultDirectory(map) {
    const defaults = map.get("defaults", true);
    const run = (0,yaml__WEBPACK_IMPORTED_MODULE_1__/* .isMap */ .jh)(defaults) ? defaults.get("run", true) : undefined;
    return (0,yaml__WEBPACK_IMPORTED_MODULE_1__/* .isMap */ .jh)(run) ? run.get("working-directory") : undefined;
}
function sourceStep(step, version) {
    if (!(0,yaml__WEBPACK_IMPORTED_MODULE_1__/* .isMap */ .jh)(step) || !step.range || !version.range)
        return false;
    return step.range[0] <= version.range[0] && step.range[1] >= version.range[1];
}
function setupSlot(document, version) {
    const root = document.contents;
    if (!(0,yaml__WEBPACK_IMPORTED_MODULE_1__/* .isMap */ .jh)(root))
        return undefined;
    for (const { key, value } of (0,_detectors_github_actions_matrix_js__WEBPACK_IMPORTED_MODULE_2__/* .jobEntries */ .IN)(root)) {
        if (!(0,yaml__WEBPACK_IMPORTED_MODULE_1__/* .isMap */ .jh)(value))
            continue;
        const steps = value.get("steps", true);
        if (!(0,yaml__WEBPACK_IMPORTED_MODULE_1__/* .isSeq */ .oP)(steps))
            continue;
        const step = steps.items.find((candidate) => sourceStep(candidate, version));
        if (!(0,yaml__WEBPACK_IMPORTED_MODULE_1__/* .isMap */ .jh)(step))
            continue;
        const job = (0,yaml__WEBPACK_IMPORTED_MODULE_1__/* .isScalar */ .jn)(key) ? String(key.value) : "composite";
        const workspace = workflowWorkspace(defaultDirectory(value) ?? defaultDirectory(root) ?? ".");
        if (workspace === undefined)
            return undefined;
        const id = step.get("id");
        const name = step.get("name");
        const slot = typeof id === "string" ? `id:${id}` : typeof name === "string" ? `name:${name}` : "anonymous";
        return {
            workspace,
            slot,
            job,
            restricted: step.has("if") || step.get("continue-on-error") === true || typeof step.get("continue-on-error") === "string",
        };
    }
    return undefined;
}
function workflowRuntimeInputs(file, runtime) {
    return (0,_detectors_github_actions_node_js__WEBPACK_IMPORTED_MODULE_3__/* .setupRuntimeInputs */ .$E)(file.contents, runtime).inputs.flatMap(({ version, scope }) => {
        const owner = setupSlot(scope.document, version);
        if (!owner)
            return [];
        const values = (0,_detectors_github_actions_matrix_js__WEBPACK_IMPORTED_MODULE_2__/* .resolveInput */ .xI)(scope, version);
        return [{ owner, values, setupLine: scope.lines.linePos(version.range?.[0] ?? 0).line }];
    });
}
function workflowRuntimeOccurrences(file, runtime) {
    return workflowRuntimeInputs(file, runtime).flatMap(({ owner, values }) => {
        const mixed = new Set(values.filter((value) => !value.expression).map((value) => value.value)).size > 1;
        return values.map(({ value, line, expression }) => ({
            ecosystem: runtime,
            identity: runtime,
            workspace: owner.workspace,
            job: owner.job,
            slot: JSON.stringify([file.path, owner.job, owner.slot]),
            source: file.path.startsWith(".github/workflows/") ? "workflow" : "composite",
            location: { path: file.path, line },
            ...runtimeRef(value),
            ...(expression ? { unresolved: "expression" } : {}),
            ...(mixed && !expression ? { exception: "mixed-versions" } : {}),
            ...(file.via ? { via: file.via } : {}),
        }));
    });
}
//# sourceMappingURL=runtimes.js.map

/***/ }),

/***/ 67897:
/***/ ((__unused_webpack___webpack_module__, __webpack_exports__, __webpack_require__) => {

/* harmony export */ __webpack_require__.d(__webpack_exports__, {
/* harmony export */   Fw: () => (/* binding */ scopeDecision),
/* harmony export */   OD: () => (/* binding */ scopeKey),
/* harmony export */   tK: () => (/* binding */ evidenceRef)
/* harmony export */ });
function scopeKey(occurrence) {
    return JSON.stringify([occurrence.ecosystem, occurrence.identity, occurrence.workspace]);
}
function evidenceRef(occurrence) {
    return occurrence.effective ?? occurrence.declared;
}
function comparableRef(occurrence, basis) {
    return basis === "declared" ? occurrence?.declared : occurrence?.effective;
}
function scopeDecision(group, base, head, ambiguous) {
    if (scopeKey(group) !== scopeKey(head))
        return { status: "excluded", reason: "different-scope" };
    const exception = head.exception ?? base?.exception;
    if (exception)
        return { status: "excluded", reason: exception };
    if (head.unresolved)
        return { status: "unresolved", reason: head.unresolved };
    if (base?.unresolved)
        return { status: "unresolved", reason: base.unresolved };
    if (ambiguous)
        return { status: "unresolved", reason: "ambiguous-match" };
    const current = comparableRef(head, group.basis);
    const original = comparableRef(base, group.basis);
    if (current === undefined || (base && original === undefined)) {
        return { status: "unresolved", reason: "missing-evidence" };
    }
    if (original === group.from && current === group.to)
        return { status: "updated", reason: "matched-upgrade" };
    if (current === group.from)
        return { status: "remaining", reason: "original-ref" };
    if (original === group.from)
        return { status: "unresolved", reason: "different-target" };
    return { status: "excluded", reason: "different-ref" };
}
//# sourceMappingURL=scope.js.map

/***/ }),

/***/ 11633:
/***/ ((__webpack_module__, __webpack_exports__, __webpack_require__) => {

__webpack_require__.a(__webpack_module__, async (__webpack_handle_async_dependencies__, __webpack_async_result__) => { try {
/* harmony export */ __webpack_require__.d(__webpack_exports__, {
/* harmony export */   S: () => (/* binding */ collectWorkflowRefs)
/* harmony export */ });
/* harmony import */ var _actions_lockfile_edges_js__WEBPACK_IMPORTED_MODULE_0__ = __webpack_require__(36016);
/* harmony import */ var _actions_lockfile_resolve_js__WEBPACK_IMPORTED_MODULE_1__ = __webpack_require__(17825);
/* harmony import */ var _upgrade_completeness_actions_js__WEBPACK_IMPORTED_MODULE_2__ = __webpack_require__(57090);
var __webpack_async_dependencies__ = __webpack_handle_async_dependencies__([_upgrade_completeness_actions_js__WEBPACK_IMPORTED_MODULE_2__]);
_upgrade_completeness_actions_js__WEBPACK_IMPORTED_MODULE_2__ = (__webpack_async_dependencies__.then ? (await __webpack_async_dependencies__)() : __webpack_async_dependencies__)[0];



function compositeOwners(files) {
    const paths = new Set(files.map(({ path }) => path));
    const edges = new Map(files.map((file) => [file.path, (0,_upgrade_completeness_actions_js__WEBPACK_IMPORTED_MODULE_2__/* .localActionCalls */ .bQ)(file, paths)]));
    const owners = new Map();
    for (const { path } of files.filter(({ path }) => path.startsWith(".github/workflows/"))) {
        const queue = [{ path, via: [path] }];
        const visited = new Set([path]);
        for (const current of queue) {
            if (current.via.length > 10)
                continue;
            for (const call of edges.get(current.path) ?? []) {
                // A reusable workflow scopes its own lockfile coverage.
                if (call.path.startsWith(".github/workflows/") || visited.has(call.path))
                    continue;
                visited.add(call.path);
                const via = [...current.via, call.ref];
                const list = owners.get(call.path) ?? [];
                list.push(via);
                owners.set(call.path, list);
                queue.push({ path: call.path, via });
            }
        }
    }
    return owners;
}
function resolveOwners(occurrence, lock, owners) {
    if (!owners?.length)
        return (0,_actions_lockfile_resolve_js__WEBPACK_IMPORTED_MODULE_1__/* .resolveActionLock */ .G)(occurrence, lock);
    const candidates = owners.map((via) => (0,_actions_lockfile_resolve_js__WEBPACK_IMPORTED_MODULE_1__/* .resolveActionLock */ .G)({ ...occurrence, via }, lock));
    const [first] = candidates;
    if (!first)
        return occurrence;
    if (candidates.some(({ effective, unresolved }) => effective !== first.effective || unresolved !== first.unresolved)) {
        return { ...occurrence, unresolved: "missing-evidence" };
    }
    return first;
}
function collectWorkflowRefs(files, lock) {
    const owners = compositeOwners(files);
    const found = new Map();
    for (const file of files) {
        for (const occurrence of (0,_upgrade_completeness_actions_js__WEBPACK_IMPORTED_MODULE_2__/* .actionOccurrences */ .ne)(file)) {
            const key = JSON.stringify([occurrence.location.path, occurrence.location.line, occurrence.identity]);
            if (!found.has(key))
                found.set(key, resolveOwners(occurrence, lock, owners.get(file.path)));
        }
    }
    const direct = [...found.values()];
    return [...direct, ...(0,_actions_lockfile_edges_js__WEBPACK_IMPORTED_MODULE_0__/* .indirectLockOccurrences */ .i)(lock, direct)];
}
//# sourceMappingURL=collect.js.map
__webpack_async_result__();
} catch(e) { __webpack_async_result__(e); } });

/***/ }),

/***/ 21248:
/***/ ((__unused_webpack___webpack_module__, __webpack_exports__, __webpack_require__) => {


// EXPORTS
__webpack_require__.d(__webpack_exports__, {
  Z: () => (/* binding */ workflowConsistencyEvidence)
});

// EXTERNAL MODULE: ./dist/src/upgrade-completeness/scope.js
var scope = __webpack_require__(67897);
;// CONCATENATED MODULE: ./dist/src/workflow-version-consistency/compare.js

function fromReview(group, entry) {
    if (entry.decision.status !== "remaining")
        return undefined;
    return {
        kind: entry.base ? "remaining" : "introduced",
        identity: group.identity,
        expected: group.to,
        observed: group.from,
        occurrence: entry.head,
    };
}
function inScope(input) {
    const result = new Map();
    for (const entry of input) {
        if (entry.ecosystem !== "actions" || entry.exception || entry.unresolved)
            continue;
        const key = (0,scope/* scopeKey */.OD)(entry);
        const group = result.get(key);
        if (group)
            group.push(entry);
        else
            result.set(key, [entry]);
    }
    return result;
}
function introduced(base, head) {
    const before = inScope(base);
    const after = inScope(head);
    const findings = [];
    for (const [key, entries] of after) {
        const previous = before.get(key);
        if (!previous?.length || entries.length < 2)
            continue;
        const uniformEvidence = [...previous, ...entries].every((entry) => (entry.effective === undefined) === (previous[0]?.effective === undefined));
        if (!uniformEvidence)
            continue;
        const expected = new Set(previous.map(scope/* evidenceRef */.tK));
        if (expected.size !== 1)
            continue;
        const [target] = expected;
        if (!target || !entries.some((entry) => (0,scope/* evidenceRef */.tK)(entry) === target))
            continue;
        const outliers = entries.filter((entry) => (0,scope/* evidenceRef */.tK)(entry) !== target);
        if (outliers.length >= entries.length - outliers.length)
            continue;
        for (const occurrence of outliers) {
            findings.push({
                kind: "introduced",
                identity: occurrence.identity,
                expected: target,
                observed: (0,scope/* evidenceRef */.tK)(occurrence),
                occurrence,
            });
        }
    }
    return findings;
}
function compareWorkflowVersions(base, head, upgrades) {
    const changed = upgrades.filter((group) => group.ecosystem === "actions");
    const newDivergence = introduced(base, head);
    const scopesWithOutliers = new Set(newDivergence.map(({ occurrence }) => (0,scope/* scopeKey */.OD)(occurrence)));
    const relevant = changed.filter((group) => !scopesWithOutliers.has((0,scope/* scopeKey */.OD)(group)));
    const reviewed = relevant.flatMap((group) => group.evidence.flatMap((entry) => fromReview(group, entry) ?? []));
    return [...reviewed, ...newDivergence];
}
//# sourceMappingURL=compare.js.map
;// CONCATENATED MODULE: ./dist/src/workflow-version-consistency/evidence.js

function workflowConsistencyEvidence(base, head, upgrades) {
    return compareWorkflowVersions(base, head, upgrades).sort((left, right) => {
        const a = left.occurrence.location;
        const b = right.occurrence.location;
        return a.path < b.path ? -1 : a.path > b.path ? 1 : a.line - b.line;
    });
}
//# sourceMappingURL=evidence.js.map

/***/ })

};
