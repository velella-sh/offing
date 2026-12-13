export const id = 407;
export const ids = [407];
export const modules = {

/***/ 13407:
/***/ ((__webpack_module__, __webpack_exports__, __webpack_require__) => {

__webpack_require__.a(__webpack_module__, async (__webpack_handle_async_dependencies__, __webpack_async_result__) => { try {
__webpack_require__.r(__webpack_exports__);
/* harmony export */ __webpack_require__.d(__webpack_exports__, {
/* harmony export */   buildImageLineage: () => (/* binding */ buildImageLineage),
/* harmony export */   digestKey: () => (/* binding */ digestKey),
/* harmony export */   repositoryLineage: () => (/* binding */ repositoryLineage)
/* harmony export */ });
/* harmony import */ var _velella_ebb_image_variants__WEBPACK_IMPORTED_MODULE_0__ = __webpack_require__(24790);
/* harmony import */ var _lifecycle_event_js__WEBPACK_IMPORTED_MODULE_1__ = __webpack_require__(54472);
/* harmony import */ var _detectors_container_image_lifecycle_js__WEBPACK_IMPORTED_MODULE_2__ = __webpack_require__(28417);
/* harmony import */ var _detectors_container_parse_image_js__WEBPACK_IMPORTED_MODULE_4__ = __webpack_require__(41026);
/* harmony import */ var _inputs_js__WEBPACK_IMPORTED_MODULE_3__ = __webpack_require__(3794);
var __webpack_async_dependencies__ = __webpack_handle_async_dependencies__([_detectors_container_image_lifecycle_js__WEBPACK_IMPORTED_MODULE_2__]);
_detectors_container_image_lifecycle_js__WEBPACK_IMPORTED_MODULE_2__ = (__webpack_async_dependencies__.then ? (await __webpack_async_dependencies__)() : __webpack_async_dependencies__)[0];





const MAXIMUM_LINKS = 128;
function nameWithTag(image) {
    return `${image.registry}/${image.repository}:${image.tag ?? "latest"}`;
}
function digestKey(image) {
    return `${image.registry}/${image.repository}@${image.digest}`;
}
function documentKey(inputs, doc) {
    return JSON.stringify([inputs.repository?.host, inputs.repository?.name, doc.path]);
}
function targetKey({ inputs, document, index }) {
    return `${documentKey(inputs, document)}:${index}`;
}
function publishedTargets(inputs) {
    const documents = new Map(inputs.documents.map((doc) => [doc.path, doc]));
    return inputs.builds.flatMap((build) => {
        const document = documents.get(build.path);
        if (!document)
            return [];
        const repository = inputs.repository;
        if (build.evidence.source && repository && build.evidence.source !== `${repository.host}/${repository.name}`)
            return [];
        return [{ inputs, document, index: build.stage, build }];
    });
}
function repositoryOf(inputs) {
    return inputs.repository ? { repository: inputs.repository.name } : {};
}
function producerFor(producers, image) {
    if (image.tag === undefined || image.tag === "latest")
        return undefined;
    const matches = producers.get(nameWithTag(image)) ?? [];
    const [first] = matches;
    return first && matches.every((entry) => targetKey(entry) === targetKey(first)) ? first : undefined;
}
function indexTarget(context, target) {
    const image = (0,_detectors_container_parse_image_js__WEBPACK_IMPORTED_MODULE_4__/* .parseImageReference */ .o)(target.build?.reference ?? "");
    if (!image)
        return;
    for (const [map, key] of [
        [context.producers, nameWithTag(image)],
        [context.targets, documentKey(target.inputs, target.document)],
    ]) {
        const entries = map.get(key);
        if (entries)
            entries.push(target);
        else
            map.set(key, [target]);
    }
}
function classify(image, context) {
    const { rule, reason } = (0,_detectors_container_image_lifecycle_js__WEBPACK_IMPORTED_MODULE_2__/* .imageLifecycle */ .cK)(image, context.rules);
    if (rule)
        return {
            status: (0,_lifecycle_event_js__WEBPACK_IMPORTED_MODULE_1__/* .reportLifecycleEvent */ .dd)(rule.event),
            ruleId: rule.id,
            ...(rule.deadline ? { deadline: rule.deadline } : {}),
        };
    if (reason)
        return { status: "unknown", reason };
    if (image.tag === undefined || image.tag === "latest") {
        return { status: "unknown", reason: "The image does not name a release tag." };
    }
    return { status: "no-data", reason: "No reviewed lifecycle rule covers this release line." };
}
function classifyUnresolved(value) {
    return {
        status: "unknown",
        reason: (0,_detectors_container_parse_image_js__WEBPACK_IMPORTED_MODULE_4__/* .isInterpolated */ .c)(value)
            ? "A build argument or variable has no usable literal default."
            : "The reference does not name a recognized image.",
    };
}
function digestLink(link, image, context) {
    const found = context.digestTags.get(digestKey(image));
    const tags = found?.tags ?? [];
    const [tag] = tags;
    if (found?.complete && tags.length === 1 && tag !== undefined) {
        const resolved = { ...image, tag };
        return { image: resolved, link: { ...link, ...classify(resolved, context), matchingTags: tags } };
    }
    return {
        link: {
            ...link,
            reason: "Add the release tag next to the digest to identify the release line.",
            ...(found && !found.complete ? { tagLookupIncomplete: true } : {}),
            ...(tags.length > 0 ? { matchingTags: tags } : {}),
        },
    };
}
function imageLink(origin, value, context) {
    const base = { ...origin, ...(origin.reference === value ? {} : { resolvedReference: value }), parents: [] };
    const image = (0,_detectors_container_parse_image_js__WEBPACK_IMPORTED_MODULE_4__/* .parseImageReference */ .o)(value);
    if (!image)
        return { link: { ...base, ...classifyUnresolved(value) } };
    const digest = image.digest === undefined ? {} : { digest: image.digest };
    if (image.digest && !image.tag)
        return digestLink({ ...base, ...digest, status: "unknown" }, image, context);
    return { image, link: { ...base, ...digest, ...classify(image, context) } };
}
/** Match only an exact official tag and any declared or resolved digest against the packaged Ebb evidence. */
function impliedBaseOs(image) {
    if (!(0,_detectors_container_image_lifecycle_js__WEBPACK_IMPORTED_MODULE_2__/* .isOfficialApplicationImage */ .Z5)(image))
        return undefined;
    if (!image.tag || image.tag === "latest")
        return "no-data";
    const tag = image.digest ? `${image.tag}@${image.digest}` : image.tag;
    const result = (0,_velella_ebb_image_variants__WEBPACK_IMPORTED_MODULE_0__/* .baseImageOf */ .IP)(`pkg:docker/${image.repository}`, tag);
    return result.status === "known" ? result : "no-data";
}
class ChainBuilder {
    context;
    stages = new Map();
    ancestors = new Set();
    links = [];
    truncated = false;
    constructor(context) {
        this.context = context;
    }
    append(link, parent) {
        if (this.links.length >= MAXIMUM_LINKS) {
            this.truncated = true;
            return undefined;
        }
        if (parent !== undefined)
            link.parents.push(parent);
        return this.links.push(link) - 1;
    }
    image(origin, value, parent) {
        const { image, link } = imageLink(origin, value, this.context);
        const producer = image && producerFor(this.context.producers, image);
        const baseOs = image && !producer ? impliedBaseOs(image) : undefined;
        if (baseOs !== undefined)
            link.baseOs = baseOs;
        const index = this.append(link, parent);
        if (index === undefined)
            return;
        if (producer?.build) {
            link.producer = {
                ...producer.build.evidence,
                ...repositoryOf(producer.inputs),
                ...(producer.inputs.repository ? { commit: producer.inputs.repository.commit } : {}),
            };
            this.stage(producer, index);
        }
    }
    alias(origin, parent) {
        return this.append({ ...origin, parents: [], status: "not-applicable" }, parent);
    }
    copy(target, copy, parent) {
        const origin = {
            reference: copy.reference,
            path: target.document.path,
            line: copy.line,
            stage: target.document.stages[target.index]?.name ?? null,
            relationship: "copy",
            ...repositoryOf(target.inputs),
        };
        if (copy.stage === undefined)
            this.image(origin, copy.reference, parent);
        else {
            const index = this.alias(origin, parent);
            if (index !== undefined)
                this.stage({ ...target, index: copy.stage }, index);
        }
    }
    stage(target, parent) {
        const { document, index } = target;
        const stage = document.stages[index];
        if (!stage)
            return;
        const key = targetKey(target);
        const existing = this.stages.get(key);
        if (existing !== undefined && parent !== undefined) {
            if (this.ancestors.has(key))
                this.truncated = true;
            else
                this.links[existing]?.parents.push(parent);
            return;
        }
        const origin = {
            reference: stage.reference,
            path: document.path,
            line: stage.line,
            stage: stage.name,
            relationship: "from",
            ...repositoryOf(target.inputs),
        };
        const next = this.links.length;
        if (next >= MAXIMUM_LINKS) {
            this.truncated = true;
            return;
        }
        this.ancestors.add(key);
        this.stages.set(key, next);
        if (stage.parent === undefined && stage.resolved.toLowerCase() !== "scratch")
            this.image(origin, stage.resolved, parent);
        else
            this.alias(origin, parent);
        if (this.links.length > next) {
            if (stage.parent !== undefined)
                this.stage({ ...target, index: stage.parent }, next);
            for (const copy of stage.copies) {
                if (this.truncated && this.links.length >= MAXIMUM_LINKS)
                    break;
                this.copy(target, copy, next);
            }
        }
        this.ancestors.delete(key);
    }
}
/** A prefix remains valid if the MCP cap stops before the remaining links. */
function inDependencyOrder(links) {
    const ordered = [];
    const indices = new Map();
    function emit(index) {
        const existing = indices.get(index);
        if (existing !== undefined)
            return existing;
        const link = links[index];
        if (!link)
            throw new Error("Invalid image lineage edge.");
        const parents = [...new Set(link.parents)].map(emit).sort((a, b) => a - b);
        const next = ordered.push({ ...link, parents }) - 1;
        indices.set(index, next);
        return next;
    }
    links.forEach((_, index) => emit(index));
    return ordered;
}
function describeChain(builder, origin) {
    return { ...origin, links: inDependencyOrder(builder.links), ...(builder.truncated ? { truncated: true } : {}) };
}
function stageChain(target, stage, context) {
    const builder = new ChainBuilder(context);
    builder.stage(target);
    return describeChain(builder, {
        image: target.build?.reference ?? `${target.document.path}:${stage.name}`,
        path: target.document.path,
        line: stage.line,
        stage: stage.name,
        ...repositoryOf(target.inputs),
    });
}
function documentChains(inputs, document, context) {
    if (document.kind !== "dockerfile") {
        return document.declarations.flatMap((declaration) => {
            if (declaration.kind !== "image" && declaration.kind !== "dynamic")
                return [];
            const builder = new ChainBuilder(context);
            const origin = { path: document.path, line: declaration.line, stage: null, ...repositoryOf(inputs) };
            builder.image({ ...origin, reference: declaration.value, relationship: "image" }, declaration.value);
            return [describeChain(builder, { ...origin, image: declaration.value })];
        });
    }
    const last = document.stages.length - 1;
    const targets = context.targets.get(documentKey(inputs, document)) ?? [];
    const selected = targets.some(({ index }) => index === last)
        ? targets
        : [...targets, { inputs, document, index: last }];
    return selected.flatMap((target) => {
        const stage = document.stages[target.index];
        return stage ? [stageChain(target, stage, context)] : [];
    });
}
function buildImageLineage(repositories, rules, digestTags = new Map()) {
    const context = {
        rules,
        producers: new Map(),
        targets: new Map(),
        digestTags,
    };
    for (const inputs of repositories) {
        for (const target of publishedTargets(inputs))
            indexTarget(context, target);
    }
    return {
        schemaVersion: "offing.lineage.v1",
        chains: repositories.flatMap((inputs) => inputs.documents.flatMap((doc) => documentChains(inputs, doc, context))),
    };
}
async function repositoryLineage(path) {
    const [inputs, rules] = await Promise.all([(0,_inputs_js__WEBPACK_IMPORTED_MODULE_3__/* .readLineageInputs */ .D)(path), (0,_detectors_container_image_lifecycle_js__WEBPACK_IMPORTED_MODULE_2__/* .loadImageRules */ .l8)()]);
    return buildImageLineage([inputs], rules);
}
//# sourceMappingURL=index.js.map
__webpack_async_result__();
} catch(e) { __webpack_async_result__(e); } });

/***/ })

};
