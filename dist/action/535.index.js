export const id = 535;
export const ids = [535];
export const modules = {

/***/ 47341:
/***/ ((__unused_webpack___webpack_module__, __webpack_exports__, __webpack_require__) => {

/* harmony export */ __webpack_require__.d(__webpack_exports__, {
/* harmony export */   b: () => (/* binding */ readArchive)
/* harmony export */ });
/* harmony import */ var node_path__WEBPACK_IMPORTED_MODULE_0__ = __webpack_require__(76760);
/* harmony import */ var tar__WEBPACK_IMPORTED_MODULE_1__ = __webpack_require__(98697);
/* harmony import */ var _inventory_js__WEBPACK_IMPORTED_MODULE_2__ = __webpack_require__(89199);



const MAX_ARCHIVE_BYTES = 8 * 1024 ** 3;
const MAX_METADATA_BYTES = 64 * 1024 ** 2;
const MAX_ENTRIES = 500_000;
function archivePath(value) {
    if (typeof value !== "string" || value.length > 1024 || [...value].some(unsafePathCharacter)) {
        throw new Error("Invalid image archive path.");
    }
    if (value.startsWith("/") || value.split("/").includes(".."))
        throw new Error("Unsafe image archive path.");
    return node_path__WEBPACK_IMPORTED_MODULE_0__.posix.normalize(value).replace(/\/$/, "");
}
function unsafePathCharacter(character) {
    const code = character.charCodeAt(0);
    return character === "\\" || code < 32 || code === 127;
}
function regular(entry) {
    return entry.type === "File" || entry.type === "OldFile" || entry.type === "ContiguousFile";
}
function budget() {
    return { entries: 0, payload: 0, metadata: 0 };
}
function readEntries(input, limits) {
    return (0,tar__WEBPACK_IMPORTED_MODULE_1__/* .entries */ .jO)(input, {
        strict: true,
        platform: "posix",
        maxMetaEntrySize: 64 * 1024,
        filter(_path, entry) {
            limits.entries += 1;
            limits.payload += entry.size;
            if (limits.entries > MAX_ENTRIES || limits.payload > MAX_ARCHIVE_BYTES) {
                throw new Error("Image archive exceeds the entry or size limit.");
            }
            return true;
        },
    });
}
async function metadata(entry, limits) {
    limits.metadata += entry.size;
    if (entry.size > 16 * 1024 ** 2 || limits.metadata > MAX_METADATA_BYTES) {
        throw new Error("Image metadata exceeds the size limit.");
    }
    return entry.text();
}
async function* chunks(file, length) {
    for (let offset = 0; offset < length;) {
        const buffer = Buffer.allocUnsafe(Math.min(length - offset, 128 * 1024));
        const { bytesRead } = await file.read(buffer, 0, buffer.length, offset);
        if (bytesRead === 0)
            throw new Error("Image archive was truncated while reading.");
        offset += bytesRead;
        yield buffer.subarray(0, bytesRead);
    }
}
function parseManifest(document) {
    if (!Array.isArray(document) || document.length !== 1 || !(0,_inventory_js__WEBPACK_IMPORTED_MODULE_2__/* .object */ .Ik)(document[0])) {
        throw new Error("Expected a docker save archive containing exactly one image and platform.");
    }
    const { Config, Layers } = document[0];
    if (!Array.isArray(Layers) || Layers.length > 128)
        throw new Error("Invalid image layer list.");
    const config = archivePath(Config);
    const layers = Layers.map(archivePath);
    if (new Set(["manifest.json", config, ...layers]).size !== layers.length + 2) {
        throw new Error("Duplicate image archive member in manifest.");
    }
    return { config, layers };
}
async function readManifest(file, length) {
    const limits = budget();
    for await (const entry of readEntries(chunks(file, length), limits)) {
        if (archivePath(entry.path) === "manifest.json" && regular(entry)) {
            return parseManifest(JSON.parse(await metadata(entry, limits)));
        }
    }
    throw new Error("Missing manifest.json; use docker image save to create the archive.");
}
const RUNTIME_BINARIES = /^(?:usr\/(?:local\/)?bin\/(?:node|python\d+(?:\.\d+)?)|usr\/local\/go\/bin\/go)$/;
function whiteout(layer, path, name) {
    const parent = node_path__WEBPACK_IMPORTED_MODULE_0__.posix.dirname(path);
    if (name === ".wh..wh..opq")
        layer.opaque.add(parent);
    else
        layer.removed.add(node_path__WEBPACK_IMPORTED_MODULE_0__.posix.join(parent, name.slice(4)));
}
async function readLayer(input, limits) {
    const layer = {
        files: new Map(),
        opaque: new Set(),
        removed: new Set(),
        nonDirectories: new Set(),
        evidenceDirectories: new Set(),
    };
    for await (const entry of readEntries(input, limits)) {
        const path = archivePath(entry.path);
        const name = node_path__WEBPACK_IMPORTED_MODULE_0__.posix.basename(path);
        if (name.startsWith(".wh.")) {
            whiteout(layer, path, name);
            continue;
        }
        layer.files.delete(path);
        const metadataFile = (0,_inventory_js__WEBPACK_IMPORTED_MODULE_2__/* .evidenceFile */ .az)(path);
        const binary = RUNTIME_BINARIES.test(path);
        if (entry.type === "Directory") {
            layer.nonDirectories.delete(path);
            if (metadataFile || binary)
                layer.evidenceDirectories.add(path);
            continue;
        }
        layer.evidenceDirectories.delete(path);
        layer.nonDirectories.add(path);
        if (!regular(entry))
            continue;
        if (metadataFile)
            layer.files.set(path, await metadata(entry, limits));
        else if (binary)
            layer.files.set(path, "");
    }
    return layer;
}
function hidden(layer, path) {
    if (layer.removed.has(path) || layer.nonDirectories.has(path) || layer.evidenceDirectories.has(path))
        return true;
    for (let parent = node_path__WEBPACK_IMPORTED_MODULE_0__.posix.dirname(path);; parent = node_path__WEBPACK_IMPORTED_MODULE_0__.posix.dirname(parent)) {
        if (layer.opaque.has(parent) || layer.removed.has(parent) || layer.nonDirectories.has(parent))
            return true;
        if (parent === ".")
            return false;
    }
}
function overlay(layers, read) {
    const files = new Map();
    for (const path of layers) {
        const layer = read.get(path);
        if (!layer)
            throw new Error(`Missing image layer ${path}.`);
        for (const existing of files.keys())
            if (hidden(layer, existing))
                files.delete(existing);
        for (const [name, content] of layer.files)
            files.set(name, content);
    }
    return files;
}
async function readArchive(file) {
    const stat = await file.stat();
    if (!stat.isFile() || stat.size > MAX_ARCHIVE_BYTES)
        throw new Error("Expected a regular image archive up to 8 GiB.");
    const manifest = await readManifest(file, stat.size);
    const limits = budget();
    const layerLimits = budget();
    const wanted = new Set(manifest.layers);
    const layers = new Map();
    let config;
    let manifestSeen = false;
    for await (const entry of readEntries(chunks(file, stat.size), limits)) {
        const path = archivePath(entry.path);
        if (!regular(entry))
            continue;
        if (path === "manifest.json") {
            if (manifestSeen)
                throw new Error("Duplicate image manifest.");
            manifestSeen = true;
        }
        else if (path === manifest.config) {
            const value = JSON.parse(await metadata(entry, limits));
            if (config || !(0,_inventory_js__WEBPACK_IMPORTED_MODULE_2__/* .object */ .Ik)(value) || value.os !== "linux")
                throw new Error("Expected one Linux image configuration.");
            config = value;
        }
        else if (wanted.has(path)) {
            if (layers.has(path))
                throw new Error(`Duplicate image layer ${path}.`);
            layers.set(path, await readLayer(entry.body, layerLimits));
        }
    }
    if (!config || !manifestSeen)
        throw new Error("Missing image configuration or manifest.");
    return { config, files: overlay(manifest.layers, layers) };
}
//# sourceMappingURL=archive.js.map

/***/ }),

/***/ 98535:
/***/ ((__webpack_module__, __webpack_exports__, __webpack_require__) => {

__webpack_require__.a(__webpack_module__, async (__webpack_handle_async_dependencies__, __webpack_async_result__) => { try {
/* harmony export */ __webpack_require__.d(__webpack_exports__, {
/* harmony export */   scanImage: () => (/* binding */ scanImage)
/* harmony export */ });
/* harmony import */ var _velella_ebb_data__WEBPACK_IMPORTED_MODULE_0__ = __webpack_require__(13557);
/* harmony import */ var _velella_ebb_registry__WEBPACK_IMPORTED_MODULE_1__ = __webpack_require__(97770);
/* harmony import */ var _check_dependency_js__WEBPACK_IMPORTED_MODULE_2__ = __webpack_require__(79715);
/* harmony import */ var _ebb_data_js__WEBPACK_IMPORTED_MODULE_3__ = __webpack_require__(99879);
/* harmony import */ var _reporters_shared_js__WEBPACK_IMPORTED_MODULE_4__ = __webpack_require__(68767);
/* harmony import */ var _input_js__WEBPACK_IMPORTED_MODULE_5__ = __webpack_require__(9951);
/* harmony import */ var _inventory_js__WEBPACK_IMPORTED_MODULE_6__ = __webpack_require__(89199);
var __webpack_async_dependencies__ = __webpack_handle_async_dependencies__([_velella_ebb_data__WEBPACK_IMPORTED_MODULE_0__, _velella_ebb_registry__WEBPACK_IMPORTED_MODULE_1__, _check_dependency_js__WEBPACK_IMPORTED_MODULE_2__, _ebb_data_js__WEBPACK_IMPORTED_MODULE_3__, _reporters_shared_js__WEBPACK_IMPORTED_MODULE_4__, _input_js__WEBPACK_IMPORTED_MODULE_5__]);
([_velella_ebb_data__WEBPACK_IMPORTED_MODULE_0__, _velella_ebb_registry__WEBPACK_IMPORTED_MODULE_1__, _check_dependency_js__WEBPACK_IMPORTED_MODULE_2__, _ebb_data_js__WEBPACK_IMPORTED_MODULE_3__, _reporters_shared_js__WEBPACK_IMPORTED_MODULE_4__, _input_js__WEBPACK_IMPORTED_MODULE_5__] = __webpack_async_dependencies__.then ? (await __webpack_async_dependencies__)() : __webpack_async_dependencies__);







async function lifecycleChecker() {
    const [runtimes, container, npm] = await Promise.all([
        (0,_check_dependency_js__WEBPACK_IMPORTED_MODULE_2__/* .systemToolRules */ .h_)(),
        (0,_ebb_data_js__WEBPACK_IMPORTED_MODULE_3__/* .loadDataFile */ .Fn)("registry/container.json"),
        (0,_ebb_data_js__WEBPACK_IMPORTED_MODULE_3__/* .loadDataFile */ .Fn)("registry/npm.json"),
    ]);
    return (0,_check_dependency_js__WEBPACK_IMPORTED_MODULE_2__/* .createDependencyChecker */ .j)([
        ...runtimes,
        ...(0,_velella_ebb_registry__WEBPACK_IMPORTED_MODULE_1__/* .validateRegistryV2 */ .mG)(container).rules,
        ...(0,_velella_ebb_registry__WEBPACK_IMPORTED_MODULE_1__/* .validateRegistryV2 */ .mG)(npm).rules,
    ]);
}
function evaluate(component, check) {
    try {
        const checked = check(component);
        if (checked.status === "affected") {
            const { location } = component;
            return {
                status: "affected",
                findings: checked.findings.map(({ ruleId, title, summary, severity, sources, deadline, replacement, migration }) => ({
                    id: `${ruleId}:${location.path}#${location.jsonPointer ?? location.line}`,
                    ruleId,
                    title,
                    summary,
                    severity,
                    sources,
                    detector: "image",
                    confidence: "exact",
                    location,
                    ...(deadline === undefined ? {} : { deadline }),
                    ...(replacement === undefined ? {} : { replacement }),
                    ...(migration === undefined ? {} : { migration }),
                })),
            };
        }
        return { status: checked.status === "not-affected" ? "not-affected" : "no-data", findings: [] };
    }
    catch (error) {
        if (!(error instanceof _check_dependency_js__WEBPACK_IMPORTED_MODULE_2__/* .CheckDependencyError */ .wb))
            throw error;
        return { status: "no-data", findings: [] };
    }
}
async function scanImage(input, root = process.cwd(), workspaceOnly = false) {
    const { config, files } = await (0,_input_js__WEBPACK_IMPORTED_MODULE_5__/* .readImage */ .A)(input, root, workspaceOnly);
    const check = await lifecycleChecker();
    const findings = new Map();
    const components = (0,_inventory_js__WEBPACK_IMPORTED_MODULE_6__/* .inventory */ .pf)(config, files).map((component) => {
        const evaluated = evaluate(component, check);
        for (const finding of evaluated.findings)
            findings.set(finding.id, finding);
        return { ...component, status: evaluated.status };
    });
    return {
        schemaVersion: "offing.scan.v1",
        root,
        scannedAt: new Date().toISOString(),
        image: { target: input.target, components },
        findings: [...findings.values()].sort(_reporters_shared_js__WEBPACK_IMPORTED_MODULE_4__/* .findingOrder */ .Od),
        diagnostics: components.length ? [] : ["No supported OS, runtime or package metadata was identified in the image."],
        data: (0,_velella_ebb_data__WEBPACK_IMPORTED_MODULE_0__/* .dataInfoFrom */ .L3)(await (0,_ebb_data_js__WEBPACK_IMPORTED_MODULE_3__/* .getActiveData */ .Z0)()),
        coverage: {
            ecosystems: components.length ? ["image"] : [],
            filesRead: [...new Set(components.map(({ location }) => location.path))].sort(),
            unsupportedFiles: [],
        },
    };
}
//# sourceMappingURL=index.js.map
__webpack_async_result__();
} catch(e) { __webpack_async_result__(e); } });

/***/ }),

/***/ 9951:
/***/ ((__webpack_module__, __webpack_exports__, __webpack_require__) => {

__webpack_require__.a(__webpack_module__, async (__webpack_handle_async_dependencies__, __webpack_async_result__) => { try {
/* harmony export */ __webpack_require__.d(__webpack_exports__, {
/* harmony export */   A: () => (/* binding */ readImage)
/* harmony export */ });
/* harmony import */ var node_child_process__WEBPACK_IMPORTED_MODULE_0__ = __webpack_require__(31421);
/* harmony import */ var node_fs__WEBPACK_IMPORTED_MODULE_1__ = __webpack_require__(73024);
/* harmony import */ var node_fs_promises__WEBPACK_IMPORTED_MODULE_2__ = __webpack_require__(51455);
/* harmony import */ var node_os__WEBPACK_IMPORTED_MODULE_3__ = __webpack_require__(48161);
/* harmony import */ var node_path__WEBPACK_IMPORTED_MODULE_4__ = __webpack_require__(76760);
/* harmony import */ var node_util__WEBPACK_IMPORTED_MODULE_5__ = __webpack_require__(57975);
/* harmony import */ var _detectors_container_parse_image_js__WEBPACK_IMPORTED_MODULE_9__ = __webpack_require__(41026);
/* harmony import */ var _offing_error_js__WEBPACK_IMPORTED_MODULE_6__ = __webpack_require__(91125);
/* harmony import */ var _paths_js__WEBPACK_IMPORTED_MODULE_7__ = __webpack_require__(63225);
/* harmony import */ var _archive_js__WEBPACK_IMPORTED_MODULE_8__ = __webpack_require__(47341);
var __webpack_async_dependencies__ = __webpack_handle_async_dependencies__([_offing_error_js__WEBPACK_IMPORTED_MODULE_6__]);
_offing_error_js__WEBPACK_IMPORTED_MODULE_6__ = (__webpack_async_dependencies__.then ? (await __webpack_async_dependencies__)() : __webpack_async_dependencies__)[0];










const execute = (0,node_util__WEBPACK_IMPORTED_MODULE_5__.promisify)(node_child_process__WEBPACK_IMPORTED_MODULE_0__.execFile);
const REFERENCE = "image:";
function reference(input) {
    if (!input.target.startsWith(REFERENCE)) {
        if (input.pull)
            throw new _offing_error_js__WEBPACK_IMPORTED_MODULE_6__/* .OffingError */ .cv("invalid-argument", "Image pulling requires an image:<ref> target.");
        return undefined;
    }
    const ref = input.target.slice(REFERENCE.length);
    if (!/^[a-zA-Z0-9][a-zA-Z0-9._/:@-]*$/.test(ref) || !(0,_detectors_container_parse_image_js__WEBPACK_IMPORTED_MODULE_9__/* .parseImageReference */ .o)(ref)) {
        throw new _offing_error_js__WEBPACK_IMPORTED_MODULE_6__/* .OffingError */ .cv("invalid-argument", "Expected image:<ref> with a literal Docker image reference.");
    }
    return ref;
}
async function readFile(path) {
    if (!(await (0,node_fs_promises__WEBPACK_IMPORTED_MODULE_2__.stat)(path)).isFile())
        throw new Error("Expected a regular image archive.");
    const file = await (0,node_fs_promises__WEBPACK_IMPORTED_MODULE_2__.open)(path, node_fs__WEBPACK_IMPORTED_MODULE_1__.constants.O_RDONLY | node_fs__WEBPACK_IMPORTED_MODULE_1__.constants.O_NONBLOCK);
    try {
        return await (0,_archive_js__WEBPACK_IMPORTED_MODULE_8__/* .readArchive */ .b)(file);
    }
    finally {
        await file.close();
    }
}
async function readLocalImage(ref, pull) {
    const cwd = await (0,node_fs_promises__WEBPACK_IMPORTED_MODULE_2__.mkdtemp)((0,node_path__WEBPACK_IMPORTED_MODULE_4__.join)((0,node_os__WEBPACK_IMPORTED_MODULE_3__.tmpdir)(), "offing-image-"));
    const options = { cwd, timeout: 10 * 60_000, windowsHide: true };
    try {
        // Pulling is explicit input acquisition. Neither inspect nor save pulls or starts an image.
        if (pull)
            await execute("docker", ["image", "pull", "--quiet", "--", ref], options);
        const inspected = await execute("docker", ["image", "inspect", "--format", "{{.Id}}", "--", ref], options);
        const id = inspected.stdout.trim();
        if (!/^sha256:[a-f0-9]{64}$/.test(id))
            throw new Error("Docker did not return one image ID.");
        const archive = (0,node_path__WEBPACK_IMPORTED_MODULE_4__.join)(cwd, "image.tar");
        await execute("docker", ["image", "save", "--output", archive, "--", id], options);
        return await readFile(archive);
    }
    finally {
        await (0,node_fs_promises__WEBPACK_IMPORTED_MODULE_2__.rm)(cwd, { recursive: true, force: true });
    }
}
async function archivePath(target, root, workspaceOnly) {
    const absolute = await (0,node_fs_promises__WEBPACK_IMPORTED_MODULE_2__.realpath)((0,node_path__WEBPACK_IMPORTED_MODULE_4__.resolve)(root, target));
    if (workspaceOnly) {
        const relative = (0,_paths_js__WEBPACK_IMPORTED_MODULE_7__/* .relativePosix */ .Yn)(await (0,node_fs_promises__WEBPACK_IMPORTED_MODULE_2__.realpath)(root), absolute);
        if (relative === ".." || relative.startsWith("../") || (0,node_path__WEBPACK_IMPORTED_MODULE_4__.isAbsolute)(relative)) {
            throw new Error("The image archive must be inside the scan root.");
        }
    }
    return absolute;
}
async function readImage(input, root, workspaceOnly) {
    const ref = reference(input);
    try {
        return ref === undefined
            ? await readFile(await archivePath(input.target, root, workspaceOnly))
            : await readLocalImage(ref, input.pull === true);
    }
    catch (error) {
        const message = error instanceof Error ? error.message.trim() : String(error);
        throw new _offing_error_js__WEBPACK_IMPORTED_MODULE_6__/* .OffingError */ .cv("invalid-input", `Cannot read image ${JSON.stringify(input.target)}: ${message}`);
    }
}
//# sourceMappingURL=input.js.map
__webpack_async_result__();
} catch(e) { __webpack_async_result__(e); } });

/***/ }),

/***/ 89199:
/***/ ((__unused_webpack___webpack_module__, __webpack_exports__, __webpack_require__) => {

/* harmony export */ __webpack_require__.d(__webpack_exports__, {
/* harmony export */   Ik: () => (/* binding */ object),
/* harmony export */   az: () => (/* binding */ evidenceFile),
/* harmony export */   pf: () => (/* binding */ inventory)
/* harmony export */ });
/* harmony import */ var _inventory_os_release_js__WEBPACK_IMPORTED_MODULE_0__ = __webpack_require__(85918);

const OS_RELEASE = ["etc/os-release", "usr/lib/os-release"];
const DPKG_STATUS = "var/lib/dpkg/status";
const APK_INSTALLED = ["lib/apk/db/installed", "var/lib/apk/db/installed"];
const PACKAGE_JSON = /(?:^|\/)node_modules\/(?:@[^/]+\/)?[^/]+\/package\.json$/;
const DIST_INFO = /(?:^|\/)(?:site|dist)-packages\/[^/]+\.dist-info\/METADATA$/;
function object(value) {
    return typeof value === "object" && value !== null && !Array.isArray(value);
}
function evidenceFile(path) {
    return (OS_RELEASE.includes(path) ||
        path === DPKG_STATUS ||
        APK_INSTALLED.includes(path) ||
        PACKAGE_JSON.test(path) ||
        DIST_INFO.test(path));
}
function field(text, prefix) {
    return text
        .split(/\r?\n/)
        .find((line) => line.startsWith(prefix))
        ?.slice(prefix.length)
        .trim();
}
function observation(kind, purl, version, path, line = 1) {
    if (typeof version !== "string" || !/^[A-Za-z0-9][A-Za-z0-9.+_:!~-]{0,127}$/.test(version))
        return [];
    return [{ kind, purl, version, location: { path, line } }];
}
function operatingSystem(files) {
    const path = OS_RELEASE.find((name) => files.has(name));
    if (!path)
        return [];
    const release = (0,_inventory_os_release_js__WEBPACK_IMPORTED_MODULE_0__/* .parseOsReleaseDocument */ .My)(files.get(path) ?? "")[0];
    const id = release?.values.get("ID")?.value.toLowerCase();
    const version = release?.values.get("VERSION_ID");
    if (!id || !/^[a-z0-9][a-z0-9._-]*$/.test(id) || !version)
        return [];
    return observation("os", `pkg:generic/${id}`, version.value, path, version.line);
}
const RUNTIMES = [
    { env: "NODE_VERSION", purl: "nodejs", binary: "usr/local/bin/node" },
    { env: "PYTHON_VERSION", purl: "python", binary: /^usr\/local\/bin\/python[0-9.]+$/ },
    { env: "GOLANG_VERSION", purl: "go", binary: "usr/local/go/bin/go" },
];
function runtimes(config, files) {
    if (!object(config.config) || !Array.isArray(config.config.Env))
        return [];
    const env = new Map();
    config.config.Env.forEach((value, index) => {
        if (typeof value !== "string")
            return;
        const split = value.indexOf("=");
        if (split !== -1)
            env.set(value.slice(0, split), { value: value.slice(split + 1), index });
    });
    return RUNTIMES.flatMap(({ env: key, purl, binary }) => {
        const variable = env.get(key);
        const present = typeof binary === "string" ? files.has(binary) : [...files.keys()].some((file) => binary.test(file));
        if (!variable || !present)
            return [];
        return observation("runtime", `pkg:generic/${purl}`, variable.value, "image-config.json").map((item) => ({
            ...item,
            location: { path: "image-config.json", jsonPointer: `/config/Env/${variable.index}` },
        }));
    });
}
function npmPackage(path, contents) {
    try {
        const value = JSON.parse(contents);
        if (!object(value) || typeof value.name !== "string" || !/^(?:@[a-z0-9._-]+\/)?[a-z0-9._-]+$/i.test(value.name)) {
            return [];
        }
        return observation("package", `pkg:npm/${value.name.replace(/^@/, "%40")}`, value.version, path).map((item) => ({
            ...item,
            location: { path, jsonPointer: "/version" },
        }));
    }
    catch {
        return [];
    }
}
function pythonPackage(path, contents) {
    const headers = contents.split(/\r?\n\r?\n/, 1)[0] ?? "";
    const name = field(headers, "Name:");
    if (!name || !/^[a-z0-9_.-]+$/i.test(name))
        return [];
    const line = headers.split(/\r?\n/).findIndex((record) => record.startsWith("Version:")) + 1;
    return observation("package", `pkg:pypi/${name.toLowerCase().replace(/[-_.]+/g, "-")}`, field(headers, "Version:"), path, line);
}
function nativeRuntime(name, version, path, line) {
    const purl = name === "nodejs" ? "nodejs" : /^python3(?:\.\d+)?$/.test(name) ? "python" : undefined;
    const upstream = /^(?:\d+:)?(\d+\.\d+\.\d+)(?:$|[-+~.])/.exec(version)?.[1];
    return purl ? observation("runtime", `pkg:generic/${purl}`, upstream, path, line) : [];
}
function nativePackages(path, contents, dpkg, distro) {
    const result = [];
    let line = 1;
    for (const stanza of contents.split(/\r?\n\r?\n/)) {
        const name = field(stanza, dpkg ? "Package:" : "P:");
        const version = field(stanza, dpkg ? "Version:" : "V:");
        const installed = !dpkg || field(stanza, "Status:")?.endsWith(" ok installed");
        if (installed && version && name && /^[a-z0-9.+_-]+$/i.test(name)) {
            const namespace = distro ? `${distro}/` : "";
            result.push(...observation("package", `pkg:${dpkg ? "deb" : "apk"}/${namespace}${name}`, version, path, line));
            result.push(...nativeRuntime(name, version, path, line));
        }
        line += stanza.split(/\r?\n/).length + 1;
    }
    return result;
}
function inventory(config, files) {
    const os = operatingSystem(files);
    const distro = os[0]?.purl.split("/")[1];
    const result = [...os, ...runtimes(config, files)];
    for (const [path, contents] of files) {
        if (PACKAGE_JSON.test(path))
            result.push(...npmPackage(path, contents));
        else if (DIST_INFO.test(path))
            result.push(...pythonPackage(path, contents));
        else if (path === DPKG_STATUS || APK_INSTALLED.includes(path)) {
            result.push(...nativePackages(path, contents, path === DPKG_STATUS, distro));
        }
        if (result.length > 50_000)
            throw new Error("Image inventory exceeds 50,000 components.");
    }
    return result.sort((a, b) => a.purl.localeCompare(b.purl, "en") ||
        a.location.path.localeCompare(b.location.path, "en") ||
        (a.location.line ?? 0) - (b.location.line ?? 0));
}
//# sourceMappingURL=inventory.js.map

/***/ })

};
