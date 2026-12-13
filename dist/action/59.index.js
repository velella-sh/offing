export const id = 59;
export const ids = [59,458];
export const modules = {

/***/ 48458:
/***/ ((__unused_webpack___webpack_module__, __webpack_exports__, __webpack_require__) => {

// ESM COMPAT FLAG
__webpack_require__.r(__webpack_exports__);

// EXPORTS
__webpack_require__.d(__webpack_exports__, {
  ACTIVE_FILE: () => (/* binding */ ACTIVE_FILE),
  BUNDLE_FILE: () => (/* binding */ BUNDLE_FILE),
  DataPinError: () => (/* binding */ DataPinError),
  SIGNATURE_FILE: () => (/* binding */ SIGNATURE_FILE),
  cachedBundleDirectory: () => (/* binding */ cachedBundleDirectory),
  configureActiveData: () => (/* binding */ configureActiveData),
  defaultCacheDirectory: () => (/* reexport */ defaultCacheDirectory),
  getActiveData: () => (/* binding */ getActiveData),
  getActiveDataSync: () => (/* binding */ getActiveDataSync),
  loadDataFile: () => (/* binding */ loadDataFile),
  loadDataFileSync: () => (/* binding */ loadDataFileSync),
  resolveActiveData: () => (/* binding */ resolveActiveData),
  resolveActiveDataSync: () => (/* binding */ resolveActiveDataSync),
  verifyDataBundle: () => (/* binding */ verifyDataBundle)
});

// EXTERNAL MODULE: external "node:fs"
var external_node_fs_ = __webpack_require__(73024);
// EXTERNAL MODULE: external "node:path"
var external_node_path_ = __webpack_require__(76760);
// EXTERNAL MODULE: ./node_modules/ebb-legacy/dist/src/data-bundle.js + 1 modules
var data_bundle = __webpack_require__(34186);
// EXTERNAL MODULE: external "node:crypto"
var external_node_crypto_ = __webpack_require__(77598);
// EXTERNAL MODULE: external "node:fs/promises"
var promises_ = __webpack_require__(51455);
// EXTERNAL MODULE: external "node:url"
var external_node_url_ = __webpack_require__(73136);
// EXTERNAL MODULE: ./node_modules/ebb-legacy/dist/src/errors.js
var errors = __webpack_require__(4655);
;// CONCATENATED MODULE: ./node_modules/ebb-legacy/dist/src/package-files.js
/* @ts-self-types="./package-files.d.ts" */





/**
 * Finds a file Ebb ships, such as `registry/npm.json`, by walking up from the calling module. Compiled code sits in
 * `dist/src/`, so the walk reaches the package root. Code bundled out of the package (the GitHub Action) finds the
 * copy its build places beside the bundle.
 * @deprecated Import from `@velella/ebb` instead; subpath imports will be removed in 1.0.
 */
async function findPackageFile(path, moduleUrl) {
    let directory = dirname(fileURLToPath(moduleUrl));
    while (true) {
        const candidate = resolve(directory, path);
        try {
            await access(candidate);
            return candidate;
        }
        catch (error) {
            if (error.code !== "ENOENT")
                throw error;
        }
        const parent = dirname(directory);
        if (parent === directory)
            throw new EbbError("package-file-not-found", `Ebb package file not found: ${path}`);
        directory = parent;
    }
}
/** Synchronous form of findPackageFile, for module initialisation. */
function findPackageFileSync(path, moduleUrl) {
    let directory = (0,external_node_path_.dirname)((0,external_node_url_.fileURLToPath)(moduleUrl));
    while (true) {
        const candidate = (0,external_node_path_.resolve)(directory, path);
        try {
            (0,external_node_fs_.accessSync)(candidate);
            return candidate;
        }
        catch (error) {
            if (error.code !== "ENOENT")
                throw error;
        }
        const parent = (0,external_node_path_.dirname)(directory);
        if (parent === directory)
            throw new errors/* EbbError */.e3("package-file-not-found", `Ebb package file not found: ${path}`);
        directory = parent;
    }
}
//# sourceMappingURL=package-files.js.map
;// CONCATENATED MODULE: ./node_modules/ebb-legacy/dist/src/data-signature.js
/* @ts-self-types="./data-signature.d.ts" */




class DataSignatureError extends Error {
    constructor(message) {
        super(message);
        this.name = "DataSignatureError";
    }
}
const TrustedRoot = {
    fromJSON(json) {
        return json;
    },
};
let bundledRoot;
/** The Sigstore public-good trusted root shipped with the package (`data/sigstore-trusted-root.json`). */
function bundledTrustedRoot() {
    bundledRoot ??= JSON.parse((0,external_node_fs_.readFileSync)(findPackageFileSync("data/sigstore-trusted-root.json", import.meta.url), "utf8"));
    return bundledRoot;
}
function extractIdentity(san) {
    if (!san)
        return "";
    const commaIdx = san.indexOf(",");
    const first = commaIdx === -1 ? san : san.slice(0, commaIdx);
    const colonIdx = first.indexOf(":");
    return colonIdx === -1 ? first.trim() : first.slice(colonIdx + 1).trim();
}
function extractOidcIssuer(certDer) {
    // Sigstore Issuer OID: 1.3.6.1.4.1.57264.1.1
    const oid = Buffer.from([0x06, 0x0a, 0x2b, 0x06, 0x01, 0x04, 0x01, 0x83, 0xbf, 0x30, 0x01, 0x01]);
    const idx = certDer.indexOf(oid);
    if (idx === -1)
        return "";
    let pos = idx + oid.length;
    // If boolean critical flag is present (01 01 xx)
    if (certDer[pos] === 0x01 && certDer[pos + 1] === 0x01) {
        pos += 3;
    }
    // Octet string tag is 0x04
    if (certDer[pos] === 0x04) {
        let len = certDer[pos + 1] ?? 0;
        pos += 2;
        if (len & 0x80) {
            const numBytes = len & 0x7f;
            len = 0;
            for (let i = 0; i < numBytes; i++) {
                len = (len << 8) | (certDer[pos++] ?? 0);
            }
        }
        // If the octet string contains an ASN.1 UTF8String (0x0c) or PrintableString (0x13) or IA5String (0x16)
        if (certDer[pos] === 0x0c || certDer[pos] === 0x13 || certDer[pos] === 0x16) {
            const subLen = certDer[pos + 1] ?? 0;
            pos += 2;
            return certDer.subarray(pos, pos + subLen).toString("utf8");
        }
        return certDer.subarray(pos, pos + len).toString("utf8");
    }
    return "";
}
/**
 * Verifies, offline, that `artifact` was signed by the signer the policy names. Checks the signature itself, the
 * certificate chain and validity against the trusted root, the transparency-log inclusion, and the certificate
 * identity and issuer. Anything else throws {@link DataSignatureError}; nothing is ever returned for a bundle that
 * did not verify.
 * @deprecated Import from `@velella/ebb` instead; subpath imports will be removed in 1.0.
 */
function verifyArtifactSignature(artifact, signatureJson, policy = data_bundle.DATA_SIGNER, trustedRoot = bundledTrustedRoot()) {
    let parsed;
    try {
        parsed = JSON.parse(signatureJson);
    }
    catch {
        throw new DataSignatureError("The signature file is not valid JSON.");
    }
    if (!parsed ||
        typeof parsed !== "object" ||
        Array.isArray(parsed) ||
        !parsed.mediaType ||
        !parsed.verificationMaterial ||
        !parsed.verificationMaterial.certificate ||
        !parsed.verificationMaterial.certificate.rawBytes ||
        !Array.isArray(parsed.verificationMaterial.tlogEntries) ||
        parsed.verificationMaterial.tlogEntries.length === 0 ||
        !parsed.messageSignature ||
        !parsed.messageSignature.messageDigest ||
        !parsed.messageSignature.messageDigest.digest ||
        !parsed.messageSignature.signature) {
        throw new DataSignatureError("The signature file is not a Sigstore bundle: missing required bundle structure");
    }
    const certDer = Buffer.from(parsed.verificationMaterial.certificate.rawBytes, "base64");
    let cert;
    try {
        cert = new external_node_crypto_.X509Certificate(certDer);
    }
    catch (error) {
        throw new DataSignatureError(`The signature did not verify: invalid certificate: ${error.message}`);
    }
    // Verify digest
    const expectedDigest = Buffer.from(parsed.messageSignature.messageDigest.digest, "base64");
    const algo = parsed.messageSignature.messageDigest.algorithm?.toLowerCase().includes("sha2_256") ||
        parsed.messageSignature.messageDigest.algorithm?.toLowerCase().includes("sha256")
        ? "sha256"
        : "sha256";
    const actualDigest = (0,external_node_crypto_.createHash)(algo).update(artifact).digest();
    if (!actualDigest.equals(expectedDigest)) {
        throw new DataSignatureError("The signature did not verify: digest mismatch");
    }
    // Verify signature
    const signatureBuffer = Buffer.from(parsed.messageSignature.signature, "base64");
    try {
        const verified = (0,external_node_crypto_.verify)(algo, artifact, cert.publicKey, signatureBuffer);
        if (!verified) {
            throw new DataSignatureError("The signature did not verify: cryptographic signature check failed");
        }
    }
    catch (error) {
        throw new DataSignatureError(`The signature did not verify: ${error.message}`);
    }
    // Verify certificate chain against trusted root CAs
    let caVerified = false;
    if (trustedRoot && Array.isArray(trustedRoot.certificateAuthorities)) {
        for (const ca of trustedRoot.certificateAuthorities) {
            const certs = ca.certChain?.certificates ?? [];
            for (const caCertItem of certs) {
                try {
                    const caCert = new external_node_crypto_.X509Certificate(Buffer.from(caCertItem.rawBytes, "base64"));
                    if (cert.verify(caCert.publicKey)) {
                        caVerified = true;
                        break;
                    }
                }
                catch {
                    // continue checking
                }
            }
            if (caVerified)
                break;
        }
    }
    if (!caVerified) {
        throw new DataSignatureError("The signature did not verify: certificate was not signed by a trusted root CA");
    }
    // Verify identity and issuer
    const identity = extractIdentity(cert.subjectAltName);
    const issuer = extractOidcIssuer(certDer);
    const pattern = new RegExp(policy.identityPattern);
    if (!pattern.test(identity)) {
        throw new DataSignatureError(`The signature did not verify: identity "${identity}" does not match policy pattern "${policy.identityPattern}"`);
    }
    if (issuer !== policy.issuer) {
        throw new DataSignatureError(`The signature did not verify: issuer "${issuer}" does not match policy issuer "${policy.issuer}"`);
    }
    return { identity, issuer };
}
//# sourceMappingURL=data-signature.js.map
// EXTERNAL MODULE: external "node:os"
var external_node_os_ = __webpack_require__(48161);
;// CONCATENATED MODULE: ./node_modules/ebb-legacy/dist/src/cache-paths.js
/* @ts-self-types="./cache-paths.d.ts" */


/**
 * Where downloaded lifecycle data is cached. Imports only Node built-ins, so a command that must start fast can
 * locate the cache without loading the data and signature code.
 */
function resolveHome(explicit) {
    if (explicit !== undefined)
        return explicit;
    try {
        return (0,external_node_os_.homedir)();
    }
    catch {
        return process.env.HOME ?? process.env.USERPROFILE ?? "";
    }
}
/**
 * Where downloaded data lives: `EBB_DATA_DIR`, else Ebb's folder in the platform's cache directory.
 * @deprecated Import from `@velella/ebb` instead; subpath imports will be removed in 1.0.
 */
function defaultCacheDirectory(env = process.env, platform = process.platform, home) {
    if (env.EBB_DATA_DIR)
        return env.EBB_DATA_DIR;
    const resolvedHome = resolveHome(home);
    if (platform === "darwin")
        return (0,external_node_path_.join)(resolvedHome, "Library", "Caches", "ebb");
    if (platform === "win32")
        return (0,external_node_path_.join)(env.LOCALAPPDATA ?? (0,external_node_path_.join)(resolvedHome, "AppData", "Local"), "ebb", "Cache");
    return (0,external_node_path_.join)(env.XDG_CACHE_HOME ?? (0,external_node_path_.join)(resolvedHome, ".cache"), "ebb");
}
//# sourceMappingURL=cache-paths.js.map
// EXTERNAL MODULE: ./node_modules/ebb-legacy/dist/src/registry.js + 3 modules
var registry = __webpack_require__(31289);
// EXTERNAL MODULE: ./node_modules/ebb-legacy/dist/src/vers/semver.js
var semver = __webpack_require__(66953);
;// CONCATENATED MODULE: ./node_modules/ebb-legacy/dist/src/version.js
/* @ts-self-types="./version.d.ts" */
/**
 * This Ebb release. Downloaded bundles name the oldest Ebb release that can read them (`minimumEbbVersion`), and
 * bundled data reports this as its version. Kept equal to `package.json` by a test.
 * @deprecated Import from `@velella/ebb` instead; subpath imports will be removed in 1.0.
 */
const VERSION = "0.2.0";
//# sourceMappingURL=version.js.map
// EXTERNAL MODULE: ./node_modules/ebb-legacy/dist/src/purl.js
var purl = __webpack_require__(62901);
// EXTERNAL MODULE: ./node_modules/ebb-legacy/dist/src/vers/compile.js
var compile = __webpack_require__(28588);
;// CONCATENATED MODULE: ./node_modules/ebb-legacy/dist/src/data/load.js
/* @ts-self-types="./load.d.ts" */
/**
 * Lazy data loading and preloading for Ebb ecosystems.
 * Supports configurable data loaders for Node, Browser, Edge, and Workers.
 */





const GENERIC_NAME_TO_ECOSYSTEM = {
    android: "android",
    cpp: "cpp",
    dart: "dart",
    database: "database",
    deno: "deno",
    dotnet: "dotnet",
    elixir: "elixir",
    go: "go",
    golang: "go",
    ios: "swift",
    java: "java",
    jdk: "java",
    kubernetes: "kubernetes",
    k8s: "kubernetes",
    node: "nodejs",
    nodejs: "nodejs",
    php: "php",
    python: "python",
    ruby: "ruby",
    rust: "rust",
    scala: "scala",
    serverless: "serverless",
    shell: "shell",
    swift: "swift",
    terraform: "terraform",
};
/** Map PURL types to the ecosystem(s) that define them. */
const PURL_TYPE_TO_ECOSYSTEMS = {
    npm: ["npm", "osv"],
    pypi: ["python", "osv"],
    cargo: ["rust", "osv"],
    golang: ["go", "osv"],
    composer: ["php", "osv"],
    gem: ["ruby", "osv"],
    nuget: ["dotnet", "osv"],
    maven: ["java", "scala", "osv"],
    pub: ["dart", "osv"],
    hex: ["elixir", "osv"],
    swift: ["swift", "osv"],
    conan: ["cpp", "osv"],
    deno: ["deno", "osv"],
    "github-actions": ["github-actions", "osv"],
    docker: ["container", "ci-images", "osv"],
    oci: ["container", "ci-images", "osv"],
    terraform: ["terraform", "osv"],
};
/** In-memory cache of loaded and compiled ecosystem rules. */
const loadedRulesByEcosystem = new Map();
/** In-flight load promises to ensure a single async load per ecosystem. */
const inFlightLoads = new Map();
let activeDataLoader;
let nodeLoaderProvider;
let loaderVersion = 0;
let activeDataSource;
function checkActiveDataChanged(current) {
    if (activeDataSource !== current) {
        loadedRulesByEcosystem.clear();
        inFlightLoads.clear();
        activeDataSource = current;
    }
}
/** Registers a Node dynamic loader provider (used in Node runtime to connect active data). */
function setNodeLoaderProvider(provider) {
    if (nodeLoaderProvider === provider)
        return;
    nodeLoaderProvider = provider;
    activeDataLoader = undefined;
    loaderVersion++;
    loadedRulesByEcosystem.clear();
    inFlightLoads.clear();
    activeDataSource = undefined;
}
/** Sets the active data loader for this process or runtime. */
function setDataLoader(loader) {
    if (activeDataLoader === loader)
        return;
    activeDataLoader = loader;
    loaderVersion++;
    loadedRulesByEcosystem.clear();
    inFlightLoads.clear();
    activeDataSource = undefined;
}
/**
 * Gets the currently active data loader.
 * In browser/worker environments, defaults to the bundled in-memory loader.
 */
function getDataLoader() {
    if (!activeDataLoader) {
        if (nodeLoaderProvider) {
            activeDataLoader = nodeLoaderProvider();
        }
        else {
            throw new Error("No DataLoader configured. Call setDataLoader() before querying ecosystem data outside configured entry points.");
        }
    }
    return activeDataLoader;
}
/** Gets the data loader version sequence, incremented on loader changes. */
function getDataLoaderVersion() {
    return loaderVersion;
}
/**
 * Returns which ecosystem(s) likely provide rules for the given PURL or bare product name.
 * If unknown or not a PURL, returns all bundled ecosystems.
 */
function purlToEcosystems(purlOrName) {
    if (!purlOrName.toLowerCase().startsWith("pkg:")) {
        // Bare product name could belong to any ecosystem.
        return BUNDLED_ECOSYSTEMS;
    }
    try {
        const parsed = parsePurl(purlOrName);
        const type = parsed.type.toLowerCase();
        if (type === "generic") {
            const eco = GENERIC_NAME_TO_ECOSYSTEM[parsed.name.toLowerCase()];
            if (eco)
                return [eco, "osv"];
        }
        const mapped = PURL_TYPE_TO_ECOSYSTEMS[type];
        return mapped ?? BUNDLED_ECOSYSTEMS;
    }
    catch {
        return BUNDLED_ECOSYSTEMS;
    }
}
/**
 * Checks whether an ecosystem's rules are currently loaded in memory.
 */
function isEcosystemLoaded(ecosystem) {
    return loadedRulesByEcosystem.has(ecosystem);
}
/**
 * Clears in-memory loaded data.
 * @internal Shared with tests and active data re-configuration.
 */
function clearLoadedEcosystems() {
    loadedRulesByEcosystem.clear();
    inFlightLoads.clear();
    activeDataLoader = undefined;
    activeDataSource = undefined;
    loaderVersion++;
}
/**
 * Asynchronously loads and parses an ecosystem's rules.
 * Deduplicates in-flight calls so concurrent requests share a single load.
 */
function loadEcosystem(ecosystem) {
    const cached = loadedRulesByEcosystem.get(ecosystem);
    if (cached !== undefined)
        return Promise.resolve(cached);
    const inFlight = inFlightLoads.get(ecosystem);
    if (inFlight !== undefined)
        return inFlight;
    const promise = (async () => {
        try {
            const loader = getDataLoader();
            checkActiveDataChanged(loader);
            // Double-check cache in case another caller populated it
            const doubleCheck = loadedRulesByEcosystem.get(ecosystem);
            if (doubleCheck !== undefined)
                return doubleCheck;
            const raw = await loader.read(`registry/${ecosystem}.json`);
            const validated = validateRegistryV2(raw);
            compileRulesVers(validated.rules);
            loadedRulesByEcosystem.set(ecosystem, validated.rules);
            return validated.rules;
        }
        finally {
            inFlightLoads.delete(ecosystem);
        }
    })();
    inFlightLoads.set(ecosystem, promise);
    return promise;
}
/**
 * Synchronously loads and parses an ecosystem's rules.
 * Uses cached data if already loaded; otherwise reads synchronously via active data loader.
 */
function loadEcosystemSync(ecosystem) {
    const loader = getDataLoader();
    checkActiveDataChanged(loader);
    const cached = loadedRulesByEcosystem.get(ecosystem);
    if (cached !== undefined)
        return cached;
    if (typeof loader.readSync !== "function") {
        throw new Error(`The configured data loader does not support synchronous loading for ecosystem "${ecosystem}". ` +
            `Call await preload(["${ecosystem}"]) or await loadEcosystem("${ecosystem}") before calling check().`);
    }
    const raw = loader.readSync(`registry/${ecosystem}.json`);
    const validated = validateRegistryV2(raw);
    compileRulesVers(validated.rules);
    loadedRulesByEcosystem.set(ecosystem, validated.rules);
    return validated.rules;
}
/**
 * Preloads ecosystem lifecycle data in memory for fast synchronous lookups.
 * In browser/worker environments using fetchLoader, call this during initialization.
 *
 * @param ecosystems - Optional list of ecosystem names to preload. If omitted, preloads all ecosystems.
 */
async function preload(ecosystems) {
    const targets = ecosystems ?? BUNDLED_ECOSYSTEMS;
    await Promise.all(targets.map((eco) => loadEcosystem(eco)));
}
//# sourceMappingURL=load.js.map
;// CONCATENATED MODULE: ./node_modules/ebb-legacy/dist/src/data-source.js
/* @ts-self-types="./data-source.d.ts" */











// Connect active data resolver to the data loader subsystem in Node
setNodeLoaderProvider(getActiveDataSync);
class DataPinError extends errors/* EbbError */.e3 {
    /** True when the pin is not a data version at all (a usage error), false when it names data that cannot be used. */
    malformed;
    /** True when the pinned version is simply not in the cache, so downloading it is the way out. */
    missing;
    constructor(message, malformed = false, missing = false) {
        super(malformed ? "invalid-data-version" : "data-unavailable", message);
        this.malformed = malformed;
        this.missing = missing;
        this.name = "DataPinError";
    }
}
const BUNDLE_FILE = "bundle.json";
const SIGNATURE_FILE = "bundle.json.sigstore.json";
const ACTIVE_FILE = "active.json";

const cachedBundleDirectory = (cache, version) => (0,external_node_path_.join)(cache, "data", version);
const isObject = (value) => typeof value === "object" && value !== null && !Array.isArray(value);
/** The latest `provenance.reviewedAt` among the rules of the given registries. */
function reviewedThrough(registries) {
    let latest = "";
    for (const registry of registries) {
        for (const rule of Array.isArray(registry.rules) ? registry.rules : []) {
            const reviewed = isObject(rule) && isObject(rule.provenance) ? rule.provenance.reviewedAt : undefined;
            if (typeof reviewed === "string" && reviewed > latest)
                latest = reviewed;
        }
    }
    return latest;
}
/**
 * Verifies a downloaded bundle and refuses it unless everything holds: the signature (checked on the exact bytes,
 * before they are trusted enough to parse), the format, compatibility with this Ebb release, completeness, and the
 * digests of every file. Throws {@link DataBundleError} with the reason.
 */
function verifyDataBundle(bytes, signatureJson, options = {}) {
    let signer;
    try {
        signer = options.verifySignature
            ? options.verifySignature(bytes, signatureJson)
            : verifyArtifactSignature(bytes, signatureJson, options.signerPolicy, options.trustedRoot);
    }
    catch (error) {
        if (error instanceof DataSignatureError)
            throw new data_bundle.DataBundleError(error.message);
        throw error;
    }
    let parsed;
    try {
        parsed = JSON.parse(Buffer.from(bytes).toString("utf8"));
    }
    catch {
        throw new data_bundle.DataBundleError("The bundle is not valid JSON.");
    }
    const [shapeProblem] = (0,data_bundle.dataBundleShapeProblems)(parsed);
    if (shapeProblem !== undefined)
        throw new data_bundle.DataBundleError(shapeProblem);
    const bundle = parsed;
    const minimum = bundle.manifest.minimumEbbVersion;
    if ((0,semver/* compareStrictSemver */.t)(options.ebbVersion ?? VERSION, minimum) < 0) {
        throw new data_bundle.DataBundleError(`The bundle needs Ebb ${minimum} or newer.`);
    }
    const listed = new Set(bundle.manifest.files.map((file) => file.path));
    const missing = data_bundle.REQUIRED_BUNDLE_PATHS.filter((path) => !listed.has(path));
    if (missing.length > 0)
        throw new data_bundle.DataBundleError(`The bundle is incomplete: ${missing.join(", ")} missing.`);
    const [integrityProblem] = (0,data_bundle.dataBundleIntegrityProblems)(bundle);
    if (integrityProblem !== undefined)
        throw new data_bundle.DataBundleError(integrityProblem);
    return { bundle, signer };
}
function readBundledSync(path) {
    return JSON.parse((0,external_node_fs_.readFileSync)(findPackageFileSync(path, import.meta.url), "utf8"));
}
function bundledData(warnings, ebbVersion) {
    let cachedReviewedThrough;
    const cache = new Map();
    const readSync = (path) => {
        if (!cache.has(path))
            cache.set(path, readBundledSync(path));
        return cache.get(path);
    };
    return {
        info: {
            source: "bundled",
            version: ebbVersion,
            createdAt: null,
            contentDigest: null,
            get reviewedThrough() {
                if (cachedReviewedThrough === undefined) {
                    const registries = data_bundle.REQUIRED_BUNDLE_PATHS.filter((path) => !path.endsWith("-shas.json")).map(readSync);
                    cachedReviewedThrough = reviewedThrough(registries);
                }
                return cachedReviewedThrough;
            },
            signer: null,
            warnings,
        },
        readSync,
        async read(path) {
            return readSync(path);
        },
    };
}
/** Active data served from a verified bundle's files. */
function dataFromBundle(source, { bundle, signer }, warnings) {
    const readSync = (path) => {
        const content = bundle.files[path];
        if (!content)
            throw new data_bundle.DataBundleError(`The data bundle has no ${path}.`);
        return content;
    };
    return {
        info: {
            source,
            version: bundle.manifest.version,
            createdAt: bundle.manifest.createdAt,
            contentDigest: bundle.manifest.contentDigest,
            reviewedThrough: reviewedThrough(Object.values(bundle.files)),
            signer,
            warnings,
        },
        readSync,
        async read(path) {
            return readSync(path);
        },
    };
}
/** Reads and verifies the cached bundle for a pinned version, or throws {@link DataPinError}. */
function loadPinnedBundle(pin, cache, options) {
    const directory = cachedBundleDirectory(cache, pin);
    let bytes;
    let signature;
    try {
        bytes = (0,external_node_fs_.readFileSync)((0,external_node_path_.join)(directory, BUNDLE_FILE));
        signature = (0,external_node_fs_.readFileSync)((0,external_node_path_.join)(directory, SIGNATURE_FILE), "utf8");
    }
    catch (error) {
        if (error.code === "ENOENT") {
            throw new DataPinError(`Lifecycle data ${pin} is pinned but is not in ${cache}.`, false, true);
        }
        throw error;
    }
    try {
        return verifyDataBundle(bytes, signature, options);
    }
    catch (error) {
        if (error instanceof data_bundle.DataBundleError)
            throw new DataPinError(`Lifecycle data ${pin} is pinned but cannot be used: ${error.message}`);
        throw error;
    }
}
/** Loads exactly the pinned data, or throws {@link DataPinError} saying how to get it. */
function pinnedData(pin, cache, ebbVersion, options) {
    if (pin === "bundled")
        return bundledData([], ebbVersion);
    if (!/^\d{4}\.\d{2}\.\d{2}(?:\.\d+)?$/.test(pin)) {
        throw new DataPinError(`"${pin}" is not a data version. Use a version such as 2026.10.01, or "bundled".`, true);
    }
    const verified = loadPinnedBundle(pin, cache, options);
    const { bundle } = verified;
    if (bundle.manifest.version !== pin)
        throw new DataPinError(`Lifecycle data ${pin} is pinned but the stored bundle says it is version ${bundle.manifest.version}.`);
    return dataFromBundle("pinned", verified, []);
}
/** The version the cache marks active, or undefined (with a warning when the marker is unusable). */
function readActiveVersion(cache, warnings) {
    try {
        const active = JSON.parse((0,external_node_fs_.readFileSync)((0,external_node_path_.join)(cache, "data", ACTIVE_FILE), "utf8"));
        const version = isObject(active) && typeof active.version === "string" ? active.version : undefined;
        if (!version || !/^\d{4}\.\d{2}\.\d{2}(?:\.\d+)?$/.test(version)) {
            warnings.push(`Ignoring downloaded lifecycle data: ${ACTIVE_FILE} does not name a valid version.`);
            return undefined;
        }
        return version;
    }
    catch (error) {
        if (error.code !== "ENOENT")
            warnings.push(`Ignoring downloaded lifecycle data: ${ACTIVE_FILE} is unreadable.`);
        return undefined;
    }
}
/** The downloaded bundle when it verifies and is newer than the bundled data; otherwise the bundled data, saying why. */
function cachedData(activeVersion, cache, ebbVersion, options, warnings) {
    const directory = cachedBundleDirectory(cache, activeVersion);
    try {
        const bytes = (0,external_node_fs_.readFileSync)((0,external_node_path_.join)(directory, BUNDLE_FILE));
        const signature = (0,external_node_fs_.readFileSync)((0,external_node_path_.join)(directory, SIGNATURE_FILE), "utf8");
        const verified = verifyDataBundle(bytes, signature, options);
        const bundled = bundledData([], ebbVersion);
        if (verified.bundle.manifest.createdAt.slice(0, 10) <= bundled.info.reviewedThrough) {
            return bundledData([
                `Downloaded lifecycle data ${verified.bundle.manifest.version} is not newer than the data bundled with Ebb ${ebbVersion}; using the bundled data.`,
            ], ebbVersion);
        }
        return dataFromBundle("cache", verified, warnings);
    }
    catch (error) {
        const reason = error instanceof data_bundle.DataBundleError
            ? error.message
            : error.code === "ENOENT"
                ? "its files are missing"
                : `it could not be read (${error.message})`;
        warnings.push(`Ignoring downloaded lifecycle data ${activeVersion}: ${reason} Using the data bundled with Ebb ${ebbVersion}.`);
        return bundledData(warnings, ebbVersion);
    }
}
/**
 * Chooses the data a scan uses. Downloaded data is used only when it verifies completely and is newer than the
 * data bundled with this release; in every other case the bundled data is used and the reason is reported in
 * `info.warnings`. Reads only local files: this function and everything it calls is offline.
 *
 * Resolution is synchronous so {@link check} can share the same active set without becoming async. The Promise
 * form {@link resolveActiveData} / {@link getActiveData} wraps the same result.
 */
function resolveActiveDataSync(options = {}) {
    const ebbVersion = options.ebbVersion ?? VERSION;
    const cache = options.cacheDirectory ?? defaultCacheDirectory();
    const warnings = [];
    if (options.pinnedVersion !== undefined)
        return pinnedData(options.pinnedVersion, cache, ebbVersion, options);
    const activeVersion = readActiveVersion(cache, warnings);
    if (!activeVersion)
        return bundledData(warnings, ebbVersion);
    return cachedData(activeVersion, cache, ebbVersion, options, warnings);
}
/** Async wrapper around {@link resolveActiveDataSync}; kept for callers that already await. */
async function resolveActiveData(options = {}) {
    return resolveActiveDataSync(options);
}
let activeSync;
let configured = {};
/**
 * The data for this process, resolved once with the options set by {@link configureActiveData}.
 * Synchronous so `check` can index the same ruleset lookup uses, without network and without becoming async.
 */
function getActiveDataSync() {
    activeSync ??= resolveActiveDataSync(configured);
    return activeSync;
}
/**
 * The data for this process, resolved once with the options set by {@link configureActiveData}.
 * Async so pin and verification failures reject the promise instead of throwing synchronously.
 * @deprecated Import from `@velella/ebb` instead; subpath imports will be removed in 1.0.
 */
async function getActiveData() {
    return getActiveDataSync();
}
/** Sets how this process resolves data (the cache directory, a pinned version) and forgets what was resolved. */
function configureActiveData(options = {}) {
    configured = options;
    activeSync = undefined;
    (0,registry/* clearRegistryCache */.J0)();
    clearLoadedEcosystems();
}
/** Reads one data file such as `registry/npm.json` from the active data. */
async function loadDataFile(path) {
    return getActiveDataSync().readSync(path);
}
/** Synchronous form of {@link loadDataFile}. */
function loadDataFileSync(path) {
    return getActiveDataSync().readSync(path);
}
//# sourceMappingURL=data-source.js.map

/***/ }),

/***/ 92059:
/***/ ((__unused_webpack___webpack_module__, __webpack_exports__, __webpack_require__) => {

// ESM COMPAT FLAG
__webpack_require__.r(__webpack_exports__);

// EXPORTS
__webpack_require__.d(__webpack_exports__, {
  LOOKUP_SCHEMA_VERSION: () => (/* binding */ LOOKUP_SCHEMA_VERSION),
  LookupError: () => (/* binding */ LookupError),
  lookupProduct: () => (/* binding */ lookupProduct),
  renderLookupText: () => (/* binding */ renderLookupText)
});

// EXTERNAL MODULE: ./node_modules/ebb-legacy/dist/src/data-bundle.js + 1 modules
var data_bundle = __webpack_require__(34186);
// EXTERNAL MODULE: ./node_modules/ebb-legacy/dist/src/data-source.js + 5 modules
var data_source = __webpack_require__(48458);
// EXTERNAL MODULE: ./node_modules/ebb-legacy/dist/src/purl.js
var src_purl = __webpack_require__(62901);
;// CONCATENATED MODULE: ./node_modules/ebb-legacy/dist/src/index-build.js
/* @ts-self-types="./index-build.d.ts" */
/**
 * Builds fast PURL identity indexes for rule and product lookups without linear scanning.
 */

/**
 * Builds a map from normalised purl identity to rules at load time.
 */
function buildPurlIndex(rules) {
    const map = new Map();
    for (const rule of rules) {
        const identity = (0,src_purl/* purlIdentity */.we)(rule.purl);
        const bucket = map.get(identity);
        if (bucket) {
            bucket.push(rule);
        }
        else {
            map.set(identity, [rule]);
        }
    }
    return map;
}
/**
 * Builds a map from normalised purl identity to products at load time.
 */
function buildProductPurlIndex(products) {
    const map = new Map();
    for (const product of products) {
        const identity = (0,src_purl/* purlIdentity */.we)(product.purl);
        map.set(identity, product);
    }
    return map;
}
/**
 * Normalises a package URL or identity string and queries a PURL index.
 */
function lookupByPurl(index, purlOrName) {
    let identity;
    try {
        const parsed = parsePurl(normalizePurl(purlOrName));
        identity = purlIdentity(parsed.type === "githubactions" ? { ...parsed, type: "github" } : parsed);
    }
    catch {
        return undefined;
    }
    return index.get(identity);
}
//# sourceMappingURL=index-build.js.map
;// CONCATENATED MODULE: ./node_modules/ebb-legacy/dist/src/product-name.js
/* @ts-self-types="./product-name.d.ts" */
/**
 * Shared product-name matching for `lookup` and `check`: alias table, product records
 * from registry rules, and the name → candidates ranking (prefer exact name, then widest).
 */

/** Common names people type that differ from the package URL or product id. */
const PRODUCT_ALIASES = {
    node: "nodejs",
    "node-js": "nodejs",
    nodejs: "nodejs",
    go: "golang",
    golang: "golang",
    py: "python",
    python3: "python",
    net: "dotnet",
    dotnet: "dotnet",
    k8s: "kubernetes",
    postgres: "postgresql",
    psql: "postgresql",
    mongo: "mongodb",
    "ruby-on-rails": "rails",
};
function trimHyphens(value) {
    let start = 0;
    while (start < value.length && value.charCodeAt(start) === 45)
        start++;
    let end = value.length;
    while (end > start && value.charCodeAt(end - 1) === 45)
        end--;
    return value.slice(start, end);
}
/** Fold a human product name so `"Left Pad"` and `"left-pad"` match. */
const normalizeProductKey = (value) => trimHyphens(value.toLowerCase().replace(/[^a-z0-9]+/g, "-"));
/** Apply {@link PRODUCT_ALIASES} after normalizing. */
function productNameQuery(name) {
    const normalized = normalizeProductKey(name);
    return PRODUCT_ALIASES[normalized] ?? normalized;
}
function productId(purl) {
    const parsed = (0,src_purl/* parsePurl */.$l)(purl);
    const parts = [parsed.type, ...(parsed.namespace ? parsed.namespace.split("/") : []), parsed.name];
    return trimHyphens(parts.join("-").replace(/[^a-zA-Z0-9]+/g, "-")).toLowerCase();
}
/** Group rules into products keyed by purl, with aliases from id, name, and namespace segments. */
function productsFromRules(rules) {
    const products = new Map();
    for (const rule of rules) {
        let product = products.get(rule.purl);
        if (!product) {
            const parsed = (0,src_purl/* parsePurl */.$l)(rule.purl);
            product = {
                id: productId(rule.purl),
                purl: rule.purl,
                name: parsed.name,
                ecosystems: [],
                aliases: new Set(),
                rules: [],
            };
            for (const alias of [product.id, parsed.name, ...(parsed.namespace ? parsed.namespace.split("/") : [])]) {
                const normalized = normalizeProductKey(alias);
                if (normalized !== "")
                    product.aliases.add(normalized);
            }
            products.set(rule.purl, product);
        }
        product.rules.push(rule);
        if (!product.ecosystems.includes(rule.ecosystem))
            product.ecosystems.push(rule.ecosystem);
    }
    for (const product of products.values())
        product.ecosystems.sort();
    return [...products.values()].sort((left, right) => left.purl.localeCompare(right.purl));
}
/**
 * Products matching a bare name after aliasing, ordered like lookup: prefer an exact
 * product name, then more rules, then id. Empty when nothing matches.
 * @deprecated Import from `@velella/ebb` instead; subpath imports will be removed in 1.0.
 */
function rankProductsForName(name, products) {
    const query = productNameQuery(name);
    if (query === "")
        return [];
    const matches = products.filter((product) => product.aliases.has(query));
    if (matches.length === 0)
        return [];
    if (matches.length === 1)
        return matches;
    const named = matches.filter((product) => normalizeProductKey(product.name) === query);
    const candidates = named.length > 0 ? named : matches;
    return [...candidates].sort((left, right) => right.rules.length - left.rules.length || left.id.localeCompare(right.id));
}
//# sourceMappingURL=product-name.js.map
// EXTERNAL MODULE: ./node_modules/ebb-legacy/dist/src/required.js
var required = __webpack_require__(28993);
// EXTERNAL MODULE: ./node_modules/ebb-legacy/dist/src/registry.js + 3 modules
var registry = __webpack_require__(31289);
// EXTERNAL MODULE: ./node_modules/ebb-legacy/dist/src/vers/compile.js
var compile = __webpack_require__(28588);
// EXTERNAL MODULE: ./node_modules/ebb-legacy/dist/src/vers.js + 5 modules
var vers = __webpack_require__(8133);
;// CONCATENATED MODULE: ./node_modules/ebb-legacy/dist/src/lookup.js
/* @ts-self-types="./lookup.d.ts" */










const LOOKUP_SCHEMA_VERSION = "ebb.lookup.v1";
class LookupError extends Error {
    constructor(message) {
        super(message);
        this.name = "LookupError";
    }
}
let loadedLookupData;
function loadLookupData() {
    loadedLookupData ??= (async () => {
        const rules = [];
        for (const ecosystem of data_bundle.BUNDLED_ECOSYSTEMS) {
            const parsedRules = (0,registry/* validateRegistryV2 */.mG)(await (0,data_source.loadDataFile)(`registry/${ecosystem}.json`)).rules;
            (0,compile/* compileRulesVers */.zo)(parsedRules);
            rules.push(...parsedRules);
        }
        const products = productsFromRules(rules);
        return {
            rules,
            rulesByIdentity: buildPurlIndex(rules),
            products,
            productsByIdentity: buildProductPurlIndex(products),
        };
    })();
    return loadedLookupData;
}
/** A rule with only symbol matchers describes an API inside a product, not the product's own lifecycle. */
const isProductRule = (rule) => rule.usage === undefined || rule.usage.some((matcher) => matcher.kind !== "symbol");
function editDistance(left, right) {
    let previous = Array.from({ length: right.length + 1 }, (_, index) => index);
    for (let row = 1; row <= left.length; row += 1) {
        const current = [row];
        for (let column = 1; column <= right.length; column += 1) {
            current[column] = Math.min((0,required/* required */.m)(previous[column], "the row above") + 1, (0,required/* required */.m)(current[column - 1], "the cell to the left") + 1, (0,required/* required */.m)(previous[column - 1], "the diagonal cell") + (left[row - 1] === right[column - 1] ? 0 : 1));
        }
        previous = current;
    }
    return (0,required/* required */.m)(previous[right.length], "the final distance");
}
function nearestProduct(query, products) {
    return products
        .map((product) => ({
        product,
        distance: Math.min(...[...product.aliases].map((alias) => editDistance(query, alias))),
    }))
        .sort((left, right) => left.distance - right.distance || left.product.id.localeCompare(right.product.id));
}
/** A package URL names one product exactly; `githubactions` is accepted as the `github` type the bundled rules use. */
function resolvePurl(name, productsByIdentity) {
    let identity;
    try {
        // User-typed PURLs may need recommended remediation (e.g. mixed-case qualifier keys).
        const parsed = (0,src_purl/* parsePurl */.$l)((0,src_purl/* normalizePurl */.P9)(name));
        identity = (0,src_purl/* purlIdentity */.we)(parsed.type === "githubactions" ? { ...parsed, type: "github" } : parsed);
    }
    catch {
        throw new LookupError(`Invalid package URL "${name}".`);
    }
    const match = productsByIdentity.get(identity);
    if (!match)
        throw new LookupError(`Unknown product "${name}". Ebb has no lifecycle rules for this package URL.`);
    return match;
}
function resolveProduct(name, data) {
    if (name.toLowerCase().startsWith("pkg:"))
        return resolvePurl(name, data.productsByIdentity);
    const ranked = rankProductsForName(name, data.products);
    if (ranked.length === 0) {
        const query = productNameQuery(name);
        const suggestions = [
            ...new Set(nearestProduct(query === "" ? normalizeProductKey(name) : query, data.products)
                .slice(0, 3)
                .map(({ product }) => product.name)),
        ];
        throw new LookupError(`Unknown product "${name}". Did you mean ${suggestions.map((id) => `"${id}"`).join(", ")}?`);
    }
    return (0,required/* required */.m)(ranked[0], "the widest matching product");
}
function versionCandidates(version) {
    return /^\d+$/.test(version) ? [version, `${version}.0.0`] : [version];
}
function matchesVersion(rule, version) {
    const compiled = (0,compile/* getCompiledVers */.aD)(rule);
    return versionCandidates(version).some((candidate) => {
        try {
            return (0,vers/* versContains */.K$)(compiled, candidate);
        }
        catch {
            return false;
        }
    });
}
const deadlineOrder = (left, right) => (left.deadline === undefined ? 1 : 0) - (right.deadline === undefined ? 1 : 0) ||
    (left.deadline ?? "").localeCompare(right.deadline ?? "") ||
    left.ruleId.localeCompare(right.ruleId);
function toFinding(rule) {
    return {
        ruleId: rule.id,
        ecosystem: rule.ecosystem,
        event: rule.event,
        severity: rule.severity,
        title: rule.title,
        summary: rule.summary,
        ...(rule.deadline === undefined ? {} : { deadline: rule.deadline }),
        ...(rule.replacement === undefined ? {} : { replacement: rule.replacement }),
        affectedVersions: rule.vers,
        sources: rule.sources,
    };
}
/**
 * Resolves a product name, and optionally a version, against the bundled rules. Names come from the product's
 * package URL, its id, and a small alias table, so `node 18` and `nodejs 18` reach the same rules. A full package
 * URL such as `pkg:docker/library/node` selects that product exactly. No network.
 * @deprecated Import `check` from `@velella/ebb` instead. Subpath imports will be removed in 1.0.
 */
async function lookupProduct(name, version) {
    const data = await loadLookupData();
    const product = resolveProduct(name, data);
    const findings = product.rules
        .filter(isProductRule)
        .filter((rule) => version === undefined || matchesVersion(rule, version))
        .map(toFinding)
        .sort(deadlineOrder);
    const primary = registry/* lifecycleEventPrecedence */.rD
        .map((event) => findings.find((finding) => finding.event === event))
        .find((finding) => finding !== undefined);
    const dated = findings
        .filter((finding) => finding.deadline !== undefined)
        .map((finding) => (0,required/* required */.m)(finding.deadline, "the finding deadline"));
    return {
        schemaVersion: LOOKUP_SCHEMA_VERSION,
        query: { name, ...(version === undefined ? {} : { version }) },
        product: {
            id: product.id,
            purl: product.purl,
            name: product.name,
            ecosystems: product.ecosystems,
        },
        ...(version === undefined ? {} : { version }),
        status: primary?.event ?? "supported",
        ...(dated.length === 0 ? {} : { deadline: dated.sort()[0] }),
        ...(primary?.replacement === undefined ? {} : { replacement: primary.replacement }),
        findings,
    };
}
/** Plain text: the verdict first, then each rule with its evidence links. */
function renderLookupText(result) {
    const lines = [
        `${result.product.name}${result.version === undefined ? "" : ` ${result.version}`} — ${result.status}`,
    ];
    if (result.deadline !== undefined)
        lines.push(`Ended: ${result.deadline}`);
    if (result.replacement !== undefined)
        lines.push(`Replacement: ${result.replacement}`);
    if (result.findings.length === 0)
        lines.push("No lifecycle rule matches this version.");
    for (const finding of result.findings) {
        lines.push(`- ${finding.event}${finding.deadline === undefined ? "" : ` ${finding.deadline}`}: ${finding.title} (${finding.severity})`);
        for (const source of finding.sources)
            lines.push(`  ${source.title}: ${source.url}`);
    }
    lines.push(`Product: ${result.product.purl}`);
    return lines.join("\n");
}
//# sourceMappingURL=lookup.js.map

/***/ })

};
