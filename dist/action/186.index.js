export const id = 186;
export const ids = [186];
export const modules = {

/***/ 34186:
/***/ ((__unused_webpack___webpack_module__, __webpack_exports__, __webpack_require__) => {

// ESM COMPAT FLAG
__webpack_require__.r(__webpack_exports__);

// EXPORTS
__webpack_require__.d(__webpack_exports__, {
  BUNDLED_ECOSYSTEMS: () => (/* reexport */ BUNDLED_ECOSYSTEMS),
  DATA_BUNDLE_SCHEMA_VERSION: () => (/* binding */ DATA_BUNDLE_SCHEMA_VERSION),
  DATA_SIGNER: () => (/* binding */ DATA_SIGNER),
  DataBundleError: () => (/* binding */ DataBundleError),
  REQUIRED_BUNDLE_PATHS: () => (/* binding */ REQUIRED_BUNDLE_PATHS),
  buildDataBundle: () => (/* binding */ buildDataBundle),
  bundleVersion: () => (/* binding */ bundleVersion),
  canonicalJson: () => (/* binding */ canonicalJson),
  computeContentDigest: () => (/* binding */ computeContentDigest),
  dataBundleIntegrityProblems: () => (/* binding */ dataBundleIntegrityProblems),
  dataBundleShapeProblems: () => (/* binding */ dataBundleShapeProblems),
  serializeDataBundle: () => (/* binding */ serializeDataBundle),
  sha256Hex: () => (/* binding */ sha256Hex)
});

// EXTERNAL MODULE: external "node:crypto"
var external_node_crypto_ = __webpack_require__(77598);
// EXTERNAL MODULE: external "node:fs/promises"
var promises_ = __webpack_require__(51455);
// EXTERNAL MODULE: external "node:path"
var external_node_path_ = __webpack_require__(76760);
// EXTERNAL MODULE: ./node_modules/ebb-legacy/dist/src/registry.js + 3 modules
var src_registry = __webpack_require__(31289);
// EXTERNAL MODULE: ./node_modules/ebb-legacy/dist/src/errors.js
var errors = __webpack_require__(4655);
;// CONCATENATED MODULE: ./node_modules/ebb-legacy/dist/src/data/ecosystems.js
/* @ts-self-types="./ecosystems.d.ts" */
/**
 * Canonical list of ecosystems bundled with Ebb.
 */
const BUNDLED_ECOSYSTEMS = [
    "android",
    "ci-images",
    "container",
    "cpp",
    "dart",
    "database",
    "deno",
    "dotnet",
    "elixir",
    "github-actions",
    "go",
    "java",
    "kubernetes",
    "nodejs",
    "npm",
    "osv",
    "php",
    "python",
    "ruby",
    "rust",
    "scala",
    "serverless",
    "shell",
    "swift",
    "terraform",
];
//# sourceMappingURL=ecosystems.js.map
;// CONCATENATED MODULE: ./node_modules/ebb-legacy/dist/src/data-bundle.js
/* @ts-self-types="./data-bundle.d.ts" */







const DATA_BUNDLE_SCHEMA_VERSION = "ebb.data-bundle.v1";
const SHA_MAP_PATH = "registry/github-actions-shas.json";
/**
 * Who may sign a data bundle: the keyless Sigstore certificate must carry this OIDC issuer and an identity
 * (the signing workflow's ref) that matches the pattern. The pattern names the repository, the workflow file, and
 * either a data release tag or the main branch (manual runs).
 */
const DATA_SIGNER = {
    issuer: "https://token.actions.githubusercontent.com",
    identityPattern: "^https://github\\.com/velella-sh/ebb/\\.github/workflows/data-release\\.yml@refs/(?:tags/data-v\\d{4}\\.\\d{2}\\.\\d{2}(?:\\.\\d+)?|heads/main)$",
};
class DataBundleError extends errors/* EbbError */.e3 {
    constructor(message) {
        super("data-unavailable", message);
        this.name = "DataBundleError";
    }
}
/**
 * Canonical JSON: object keys sorted by UTF-16 code unit at every level, no insignificant whitespace, integers
 * only. The same data always gives the same text, whatever the formatting or key order of the source files.
 */
function canonicalJson(value) {
    if (value === null || typeof value === "boolean" || typeof value === "string")
        return JSON.stringify(value);
    if (typeof value === "number") {
        if (!Number.isSafeInteger(value))
            throw new DataBundleError(`Canonical JSON allows integers only, found ${value}.`);
        return String(value);
    }
    if (Array.isArray(value))
        return `[${value.map(canonicalJson).join(",")}]`;
    if (typeof value === "object") {
        const entries = Object.entries(value)
            .filter(([, item]) => item !== undefined)
            .sort(([left], [right]) => (left < right ? -1 : left > right ? 1 : 0));
        return `{${entries.map(([key, item]) => `${JSON.stringify(key)}:${canonicalJson(item)}`).join(",")}}`;
    }
    throw new DataBundleError(`Cannot write a ${typeof value} as canonical JSON.`);
}
const sha256Hex = (text) => (0,external_node_crypto_.createHash)("sha256").update(text).digest("hex");
/** The content address of a set of files: SHA-256 of the sorted "<path> <sha256>" lines. */
function computeContentDigest(files) {
    const lines = [...files]
        .sort((left, right) => (left.path < right.path ? -1 : left.path > right.path ? 1 : 0))
        .map((file) => `${file.path} ${file.sha256}\n`)
        .join("");
    return `sha256:${sha256Hex(lines)}`;
}
function describeFile(_path, content) {
    const canonical = canonicalJson(content);
    return { sha256: sha256Hex(canonical), bytes: Buffer.byteLength(canonical, "utf8") };
}
function bundleVersion(createdAt, revision = 1) {
    if (!/^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}Z$/.test(createdAt)) {
        throw new DataBundleError(`createdAt must be UTC like 2026-10-16T09:30:00Z, received "${createdAt}".`);
    }
    if (!Number.isInteger(revision) || revision < 1)
        throw new DataBundleError("revision must be a positive integer.");
    const day = createdAt.slice(0, 10).replaceAll("-", ".");
    return revision === 1 ? day : `${day}.${revision}`;
}
async function readJson(root, path) {
    const value = JSON.parse(await (0,promises_.readFile)((0,external_node_path_.resolve)(root, path), "utf8"));
    if (typeof value !== "object" || value === null || Array.isArray(value))
        throw new DataBundleError(`${path} must be a JSON object.`);
    return value;
}
/**
 * Builds the data bundle from `registry/`: every registry validated, every file digested, nothing time-dependent.
 * @deprecated Import from `@velella/ebb` instead; subpath imports will be removed in 1.0.
 */
async function buildDataBundle(options) {
    const root = options.root ?? process.cwd();
    const version = bundleVersion(options.createdAt, options.revision);
    const files = {};
    const entries = [];
    for (const ecosystem of BUNDLED_ECOSYSTEMS) {
        const path = `registry/${ecosystem}.json`;
        const content = await readJson(root, path);
        const registry = (0,src_registry/* validateRegistryV2 */.mG)(content);
        if (registry.ecosystem !== ecosystem)
            throw new DataBundleError(`${path} declares ecosystem "${registry.ecosystem}".`);
        files[path] = content;
        entries.push({
            path,
            kind: "registry",
            ecosystem,
            schemaVersion: registry.schemaVersion,
            rules: registry.rules.length,
            maxReviewAgeDays: registry.freshness?.maxReviewAgeDays ?? src_registry/* DEFAULT_MAX_REVIEW_AGE_DAYS */.Q,
            ...describeFile(path, content),
        });
    }
    const shaMap = await readJson(root, SHA_MAP_PATH);
    files[SHA_MAP_PATH] = shaMap;
    entries.push({ path: SHA_MAP_PATH, kind: "sha-map", ...describeFile(SHA_MAP_PATH, shaMap) });
    entries.sort((left, right) => (left.path < right.path ? -1 : 1));
    return {
        manifest: {
            schemaVersion: DATA_BUNDLE_SCHEMA_VERSION,
            version,
            createdAt: options.createdAt,
            minimumEbbVersion: options.minimumEbbVersion,
            contentDigest: computeContentDigest(entries),
            files: entries,
        },
        files,
    };
}
/** The bytes that are signed and published: the bundle in canonical JSON plus a final newline. */
const serializeDataBundle = (bundle) => `${canonicalJson(bundle)}\n`;
/**
 * Checks that a bundle is internally consistent: every listed file is present with the listed digest, size, and
 * registry facts, nothing extra is present, and the content address matches. Returns the problems found.
 */
function dataBundleIntegrityProblems(bundle) {
    const problems = [];
    const listed = new Set();
    for (const entry of bundle.manifest.files) {
        if (listed.has(entry.path))
            problems.push(`${entry.path} is listed twice.`);
        listed.add(entry.path);
        const content = bundle.files[entry.path];
        if (!content) {
            problems.push(`${entry.path} is listed but missing.`);
            continue;
        }
        let actual;
        try {
            actual = describeFile(entry.path, content);
        }
        catch (error) {
            problems.push(`${entry.path}: ${error.message}`);
            continue;
        }
        if (actual.sha256 !== entry.sha256)
            problems.push(`${entry.path} does not match its digest.`);
        else if (actual.bytes !== entry.bytes)
            problems.push(`${entry.path} has ${actual.bytes} bytes, not ${entry.bytes}.`);
        if (entry.kind === "registry") {
            try {
                const registry = (0,src_registry/* validateRegistryV2 */.mG)(content);
                if (registry.ecosystem !== entry.ecosystem)
                    problems.push(`${entry.path} declares ecosystem "${registry.ecosystem}", not "${entry.ecosystem}".`);
                if (registry.rules.length !== entry.rules)
                    problems.push(`${entry.path} has ${registry.rules.length} rules, not ${entry.rules}.`);
            }
            catch (error) {
                problems.push(`${entry.path} is not a valid registry: ${error.message.split("\n")[0]}`);
            }
        }
    }
    for (const path of Object.keys(bundle.files))
        if (!listed.has(path))
            problems.push(`${path} is present but not listed.`);
    if (computeContentDigest(bundle.manifest.files) !== bundle.manifest.contentDigest)
        problems.push("The content digest does not match the listed files.");
    return problems;
}
const VERSION_PATTERN = /^\d{4}\.(?:0[1-9]|1[0-2])\.(?:0[1-9]|[12]\d|3[01])(?:\.[1-9]\d*)?$/;
const CREATED_AT_PATTERN = /^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}Z$/;
const SEMVER_PATTERN = /^\d+\.\d+\.\d+(?:-[0-9A-Za-z.-]+)?$/;
const PATH_PATTERN = /^registry\/[a-z0-9][a-z0-9-]*\.json$/;
/** Manifest fields that must be strings matching a pattern, with the problem to report when one does not. */
const MANIFEST_STRING_FIELDS = [
    ["version", VERSION_PATTERN, "The version must look like 2026.10.16."],
    ["createdAt", CREATED_AT_PATTERN, "createdAt must be UTC like 2026-10-16T09:30:00Z."],
    ["minimumEbbVersion", SEMVER_PATTERN, "minimumEbbVersion must be a semantic version."],
    ["contentDigest", /^sha256:[a-f0-9]{64}$/, "The content digest is malformed."],
];
function isBundleObject(item) {
    return typeof item === "object" && item !== null && !Array.isArray(item);
}
function manifestProblems(manifest) {
    const problems = [];
    if (manifest.schemaVersion !== DATA_BUNDLE_SCHEMA_VERSION)
        problems.push(`Unsupported bundle format "${String(manifest.schemaVersion)}".`);
    for (const [key, pattern, problem] of MANIFEST_STRING_FIELDS) {
        const field = manifest[key];
        if (typeof field !== "string" || !pattern.test(field))
            problems.push(problem);
    }
    return problems;
}
/** The problem with one manifest file entry, or undefined when it is well formed. */
function manifestEntryProblem(entry) {
    if (!isBundleObject(entry) || typeof entry.path !== "string" || !PATH_PATTERN.test(entry.path))
        return "A manifest entry has an unsafe or missing path.";
    if (typeof entry.sha256 !== "string" ||
        !/^[a-f0-9]{64}$/.test(entry.sha256) ||
        !Number.isInteger(entry.bytes) ||
        (entry.kind !== "registry" && entry.kind !== "sha-map"))
        return `${entry.path} has a malformed manifest entry.`;
    return undefined;
}
/**
 * Checks the shape of a parsed bundle by hand (the published JSON Schema is the reference; this is the runtime
 * form, so the package needs no schema validator). Returns the problems found; an empty list means the document
 * can be handed to {@link dataBundleIntegrityProblems}.
 */
function dataBundleShapeProblems(value) {
    if (!isBundleObject(value) || !isBundleObject(value.manifest) || !isBundleObject(value.files))
        return ["The bundle must have a manifest and files."];
    const manifest = value.manifest;
    const problems = manifestProblems(manifest);
    if (!Array.isArray(manifest.files) || manifest.files.length === 0) {
        problems.push("The manifest lists no files.");
        return problems;
    }
    for (const entry of manifest.files) {
        const problem = manifestEntryProblem(entry);
        if (problem !== undefined)
            problems.push(problem);
    }
    for (const [path, content] of Object.entries(value.files))
        if (!PATH_PATTERN.test(path) || !isBundleObject(content))
            problems.push(`${path} is not a valid bundle file.`);
    return problems;
}
/** The registries and the SHA map a complete bundle must carry, so a partial bundle is never half-used. */
const REQUIRED_BUNDLE_PATHS = [
    ...BUNDLED_ECOSYSTEMS.map((ecosystem) => `registry/${ecosystem}.json`),
    SHA_MAP_PATH,
];
//# sourceMappingURL=data-bundle.js.map

/***/ }),

/***/ 4655:
/***/ ((__unused_webpack___webpack_module__, __webpack_exports__, __webpack_require__) => {

/* harmony export */ __webpack_require__.d(__webpack_exports__, {
/* harmony export */   e3: () => (/* binding */ EbbError)
/* harmony export */ });
/* unused harmony exports EBB_ERROR_CODES, docsLink */
/* @ts-self-types="./errors.d.ts" */
/** The reason codes Ebb's errors carry. Callers map them to their own failure classes; a code is never renamed. */
const EBB_ERROR_CODES = (/* unused pure expression or super */ null && ([
    "invalid-purl",
    "invalid-version",
    "invalid-data-version",
    "data-unavailable",
    "data-update-failed",
    "invalid-date",
    "package-file-not-found",
    "internal",
]));
/** Returns the documentation anchor link for a given Ebb error code. */
function docsLink(code) {
    return `https://github.com/velella-sh/ebb/blob/main/docs/ERRORS.md#${code}`;
}
/**
 * An error with a stable reason code. Every error Ebb throws on purpose extends it.
 * @deprecated Import from `@velella/ebb` instead; subpath imports will be removed in 1.0.
 */
class EbbError extends Error {
    code;
    constructor(code, message) {
        const link = docsLink(code);
        const suffix = ` ${link}`;
        const formatted = new.target === EbbError && !message.endsWith(link) ? `${message}${suffix}` : message;
        super(formatted);
        this.name = "EbbError";
        this.code = code;
    }
}
//# sourceMappingURL=errors.js.map

/***/ }),

/***/ 62901:
/***/ ((__unused_webpack___webpack_module__, __webpack_exports__, __webpack_require__) => {

/* harmony export */ __webpack_require__.d(__webpack_exports__, {
/* harmony export */   $l: () => (/* binding */ parsePurl),
/* harmony export */   P9: () => (/* binding */ normalizePurl),
/* harmony export */   we: () => (/* binding */ purlIdentity)
/* harmony export */ });
/* unused harmony exports PurlError, formatPurl */
/* harmony import */ var _errors_js__WEBPACK_IMPORTED_MODULE_0__ = __webpack_require__(4655);
/* @ts-self-types="./purl.d.ts" */
/**
 * Package URL (PURL) parsing and canonical formatting.
 * https://github.com/package-url/purl-spec
 */

class PurlError extends _errors_js__WEBPACK_IMPORTED_MODULE_0__/* .EbbError */ .e3 {
    constructor(message) {
        super("invalid-purl", message);
        this.name = "PurlError";
    }
}
const TYPE_PATTERN = /^[a-z][a-z0-9.+-]*$/;
/**
 * A qualifier key is a lowercase ASCII letter, then letters, digits, `.`, `-`, or `_`.
 * Keys are not percent-encoded. ECMA-427 clause 5.6.6.
 */
const QUALIFIER_KEY = /^[a-z][a-z0-9._-]*$/;
function decode(segment) {
    try {
        return decodeURIComponent(segment);
    }
    catch {
        throw new PurlError(`Invalid percent-encoding in "${segment}".`);
    }
}
/**
 * Percent-encode one component segment per ECMA-427 clause 5.4.
 * Alphanumeric, punctuation `.-_~`, and `:` stay literal; every other
 * UTF-8 byte becomes `%HH`. Separator characters inside a segment
 * (`/@?#=&`) are encoded so they cannot be read as PURL delimiters.
 */
const ENCODE_SAFE = /[A-Za-z0-9._~:-]/;
const utf8 = new TextEncoder();
function encode(segment) {
    let result = "";
    for (const char of segment) {
        if (ENCODE_SAFE.test(char)) {
            result += char;
            continue;
        }
        for (const byte of utf8.encode(char)) {
            result += `%${byte.toString(16).toUpperCase().padStart(2, "0")}`;
        }
    }
    return result;
}
/**
 * Drops trailing `/` characters from a PURL path. A PURL comes from repository files and lockfiles,
 * so it is untrusted: the loop stays linear where `/\/+$/` backtracks quadratically on a long run of
 * slashes (`js/polynomial-redos`).
 */
function trimTrailingSlashes(value) {
    let end = value.length;
    while (end > 0 && value.charCodeAt(end - 1) === 0x2f)
        end -= 1;
    return end === value.length ? value : value.slice(0, end);
}
const TYPE_RULES = {
    bitbucket: { lowercaseNamespace: true, lowercaseName: true, namespace: "required" },
    brew: { lowercaseNamespace: true, lowercaseName: true },
    "chrome-extension": {
        namespace: "prohibited",
        lowercaseName: true,
        namePattern: /^[a-p]{32}$/,
        versionPattern: /^\d+(\.\d+){0,3}$/,
    },
    composer: { lowercaseNamespace: true, lowercaseName: true },
    cpan: { uppercaseNamespace: true, namePattern: /^(?!.*::).+/ },
    docker: { lowercaseNamespace: true, lowercaseName: true },
    git: { lowercaseNamespace: true, lowercaseName: true, namespace: "required", pathStyle: "git" },
    github: { lowercaseNamespace: true, lowercaseName: true, namespace: "required" },
    golang: { lowercaseNamespace: true, lowercaseName: true },
    huggingface: { lowercaseVersion: true, namespace: "required" },
    julia: { namespace: "prohibited", requireQualifiers: ["uuid"] },
    mlflow: {
        namespace: "prohibited",
        transformName: (name, qualifiers) => {
            const repositoryUrl = qualifiers?.repository_url?.toLowerCase() ?? "";
            // Databricks model names are case-insensitive; Azure ML keeps the given case.
            if (repositoryUrl.includes("databricks"))
                return name.toLowerCase();
            return name;
        },
    },
    npm: { lowercaseNamespace: true, lowercaseName: true },
    otp: { lowercaseName: true, namespace: "prohibited" },
    pub: { lowercaseName: true },
    pypi: {
        namespace: "prohibited",
        transformName: (name) => name.toLowerCase().replace(/_/g, "-"),
    },
    rpm: { lowercaseNamespace: true, namespace: "required" },
    swift: { namespace: "required" },
    vcpkg: { namespace: "prohibited" },
    "vscode-extension": { namespace: "required" },
};
function typeRule(type) {
    return TYPE_RULES[type];
}
function normalize(purl) {
    const type = purl.type.toLowerCase();
    const rule = typeRule(type);
    const qualifiers = canonicalQualifiers(purl.qualifiers);
    let namespace = purl.namespace;
    let name = purl.name;
    let version = purl.version;
    if (rule?.lowercaseNamespace && namespace)
        namespace = namespace.toLowerCase();
    if (rule?.uppercaseNamespace && namespace)
        namespace = namespace.toUpperCase();
    if (rule?.lowercaseName)
        name = name.toLowerCase();
    if (rule?.transformName)
        name = rule.transformName(name, qualifiers);
    if (rule?.lowercaseVersion && version !== undefined)
        version = version.toLowerCase();
    if (rule?.namespace === "required" && !namespace) {
        throw new PurlError(`PURL type "${type}" requires a namespace.`);
    }
    if (rule?.namespace === "prohibited" && namespace) {
        throw new PurlError(`PURL type "${type}" must not have a namespace.`);
    }
    if (rule?.namePattern && !rule.namePattern.test(name)) {
        throw new PurlError(`Invalid PURL name "${name}" for type "${type}".`);
    }
    if (rule?.versionPattern && version !== undefined && !rule.versionPattern.test(version)) {
        throw new PurlError(`Invalid PURL version "${version}" for type "${type}".`);
    }
    if (rule?.requireQualifiers) {
        for (const key of rule.requireQualifiers) {
            if (!qualifiers?.[key])
                throw new PurlError(`PURL type "${type}" requires qualifier "${key}".`);
        }
    }
    const subpath = normalizeSubpath(purl.subpath);
    return {
        type,
        ...(namespace ? { namespace } : {}),
        name,
        ...(version !== undefined ? { version } : {}),
        ...(qualifiers ? { qualifiers } : {}),
        ...(subpath ? { subpath } : {}),
    };
}
/**
 * Qualifier rules from the spec: lowercase keys, drop empty values, reject a repeated key,
 * and keep the map sorted by key so the canonical string and the parsed object agree.
 */
function canonicalQualifiers(qualifiers) {
    if (!qualifiers)
        return undefined;
    const entries = [];
    const seen = new Set();
    for (const [rawKey, rawValue] of Object.entries(qualifiers)) {
        if (!rawValue)
            continue;
        const key = rawKey.toLowerCase();
        if (!QUALIFIER_KEY.test(key))
            throw new PurlError(`Invalid qualifier key "${rawKey}".`);
        if (seen.has(key))
            throw new PurlError(`Duplicate qualifier key "${key}".`);
        seen.add(key);
        entries.push([key, rawValue]);
    }
    if (entries.length === 0)
        return undefined;
    entries.sort(([left], [right]) => left.localeCompare(right));
    return Object.fromEntries(entries);
}
/**
 * Subpath rules from the spec: split on `/`, drop empty, `.`, and `..` segments.
 * A segment must not contain `/`. ECMA-427 clause 5.6.7.
 */
function normalizeSubpath(subpath) {
    if (subpath === undefined || subpath === "")
        return undefined;
    const segments = subpath.split("/").filter((segment) => segment && segment !== "." && segment !== "..");
    return segments.length > 0 ? segments.join("/") : undefined;
}
/**
 * Parse the `#subpath` fragment: percent-decode each segment, then apply the
 * same empty / `.` / `..` rules as normalize. How-to-parse procedure.
 */
function parseSubpath(raw) {
    const segments = [];
    for (const part of raw.split("/")) {
        if (!part)
            continue;
        const segment = decode(part);
        if (!segment || segment === "." || segment === "..")
            continue;
        if (segment.includes("/"))
            throw new PurlError(`Invalid subpath segment "${part}".`);
        segments.push(segment);
    }
    return segments.length > 0 ? segments.join("/") : undefined;
}
/** Splits the `#subpath` fragment off a PURL once from the right. */
function takeSubpath(rest) {
    const hash = rest.lastIndexOf("#");
    if (hash < 0)
        return { rest };
    const subpath = parseSubpath(rest.slice(hash + 1));
    return { rest: rest.slice(0, hash), ...(subpath ? { subpath } : {}) };
}
/**
 * Parse the `?qualifiers` query into a map.
 * ECMA-427 §5.6.6: a key shall be lowercase ASCII. Required parse rejects a
 * non-lowercase key; lenient parse (recommended remediation) lowercases it.
 */
function parseQualifiers(query, value, options) {
    const qualifiers = {};
    for (const pair of query.split("&")) {
        if (!pair)
            continue;
        const equals = pair.indexOf("=");
        if (equals < 0)
            throw new PurlError(`Invalid qualifier "${pair}": missing "=" in ${value}`);
        if (equals === 0)
            throw new PurlError(`Invalid qualifier "${pair}": missing key in ${value}`);
        const qualifierValue = decode(pair.slice(equals + 1));
        // An empty value is the same as omitting the pair. Skip it before the duplicate check
        // so `foo=1&foo=` stays a single `foo`.
        if (!qualifierValue)
            continue;
        const rawKey = pair.slice(0, equals);
        if (!options.lowercaseQualifierKeys && rawKey !== rawKey.toLowerCase()) {
            throw new PurlError(`Qualifier key "${rawKey}" must be lowercase in ${value}`);
        }
        const key = rawKey.toLowerCase();
        if (!QUALIFIER_KEY.test(key))
            throw new PurlError(`Invalid qualifier key "${rawKey}".`);
        if (Object.hasOwn(qualifiers, key))
            throw new PurlError(`Duplicate qualifier key "${key}" in ${value}`);
        qualifiers[key] = qualifierValue;
    }
    return qualifiers;
}
/**
 * When `?` appears before any `/`, the string before `?` is the type with no name.
 * Check it here so `pkg:n&g?…` names an invalid type instead of a bogus qualifier.
 */
function requireTypeBeforeQuery(beforeQuery, value) {
    if (!beforeQuery)
        throw new PurlError(`PURL is missing a type: ${value}`);
    if (beforeQuery.includes("/"))
        return;
    const type = beforeQuery.toLowerCase();
    if (!TYPE_PATTERN.test(type))
        throw new PurlError(`Invalid PURL type "${type}".`);
    throw new PurlError(`PURL is missing a name: ${value}`);
}
/** Splits the `?qualifiers` query off a PURL. */
function takeQualifiers(rest, value, options) {
    const question = rest.indexOf("?");
    if (question < 0)
        return { rest };
    requireTypeBeforeQuery(rest.slice(0, question), value);
    return {
        rest: rest.slice(0, question),
        qualifiers: parseQualifiers(rest.slice(question + 1), value, options),
    };
}
/**
 * Reads the lowercased type before the first `/`, then the path after it.
 * Leading slashes after `pkg:` are ignored for `pkg:/type/name`, but a lone
 * `pkg:/name` has an empty type and must say so (not "missing a name").
 */
function splitTypeAndPath(rest, value) {
    const hadLeadingSlash = rest.startsWith("/");
    rest = rest.replace(/^\/+/, "");
    const slash = rest.indexOf("/");
    if (slash < 0) {
        if (!rest || hadLeadingSlash)
            throw new PurlError(`PURL is missing a type: ${value}`);
        throw new PurlError(`PURL is missing a name: ${value}`);
    }
    const type = rest.slice(0, slash).toLowerCase();
    if (!TYPE_PATTERN.test(type))
        throw new PurlError(`Invalid PURL type "${type}".`);
    return { type, rest: trimTrailingSlashes(rest.slice(slash + 1)) };
}
/**
 * Splits the `@version` suffix off a PURL path once from the right.
 * When `@` is the first character and the rest still contains `/` (for example
 * an npm scope `@babel/core`), that `@` belongs to the path, not the version.
 * A lone `@1.2.3` with no `/` stays a version with a missing name.
 */
function takeVersion(rest) {
    const at = rest.lastIndexOf("@");
    if (at < 0)
        return { rest };
    if (at === 0 && rest.includes("/", 1))
        return { rest };
    return { rest: rest.slice(0, at), version: decode(rest.slice(at + 1)) };
}
/**
 * Splits the path into namespace and name. Most types use the last segment as the name;
 * `git` keeps the repository path (with `/`) in the name and only the host in the namespace.
 * A trailing `/` means the name is missing (`pkg:swift/github.com/Alamofire/@1.0`).
 */
function splitName(rest, value, type) {
    if (!rest || rest.endsWith("/"))
        throw new PurlError(`PURL is missing a name: ${value}`);
    const segments = rest.split("/").filter(Boolean).map(decode);
    if (segments.length === 0)
        throw new PurlError(`PURL is missing a name: ${value}`);
    if (typeRule(type)?.pathStyle === "git") {
        const namespace = segments[0];
        const name = segments.slice(1).join("/");
        if (!namespace || !name)
            throw new PurlError(`PURL is missing a name: ${value}`);
        return { name, namespace };
    }
    const name = segments.pop();
    if (!name)
        throw new PurlError(`PURL is missing a name: ${value}`);
    return {
        name,
        namespace: segments.length > 0 ? segments.join("/") : undefined,
    };
}
/**
 * Parse a PURL string into components.
 * Qualifier keys must already be lowercase (ECMA-427 §5.6.6). Use
 * {@link normalizePurl} when the input may need recommended remediation.
 * @deprecated Import from `@velella/ebb` instead; subpath imports will be removed in 1.0.
 */
function parsePurl(value) {
    return parsePurlInternal(value, { lowercaseQualifierKeys: false });
}
function parsePurlInternal(value, options) {
    if (!value.trim().startsWith("pkg:"))
        throw new PurlError(`PURL must start with "pkg:": ${value}`);
    // Keep leading slashes so splitTypeAndPath can tell `pkg:/x` (empty type) from `pkg:x` (no name).
    const body = value.trim().slice(4);
    const { rest: withoutSubpath, subpath } = takeSubpath(body);
    const { rest: withoutQuery, qualifiers } = takeQualifiers(withoutSubpath, value, options);
    const { type, rest: path } = splitTypeAndPath(withoutQuery, value);
    const { rest: withoutVersion, version } = takeVersion(path);
    const { name, namespace } = splitName(withoutVersion, value, type);
    return normalize({
        type,
        ...(namespace ? { namespace } : {}),
        name,
        ...(version ? { version } : {}),
        ...(qualifiers ? { qualifiers } : {}),
        ...(subpath ? { subpath } : {}),
    });
}
function formatPurl(purl) {
    const canonical = normalize(purl);
    if (!TYPE_PATTERN.test(canonical.type))
        throw new PurlError(`Invalid PURL type "${canonical.type}".`);
    if (!canonical.name)
        throw new PurlError("PURL name is required.");
    let result = `pkg:${canonical.type}/`;
    if (canonical.namespace) {
        result += `${canonical.namespace.split("/").filter(Boolean).map(encode).join("/")}/`;
    }
    // `git` names are a repository path: encode each segment, keep `/` as a separator.
    // Every other type treats the name as one segment, so `/` is percent-encoded.
    result +=
        typeRule(canonical.type)?.pathStyle === "git"
            ? canonical.name.split("/").filter(Boolean).map(encode).join("/")
            : encode(canonical.name);
    if (canonical.version)
        result += `@${encode(canonical.version)}`;
    if (canonical.qualifiers) {
        const pairs = Object.entries(canonical.qualifiers).map(([key, qualifierValue]) => `${key}=${encode(qualifierValue)}`);
        result += `?${pairs.join("&")}`;
    }
    if (canonical.subpath) {
        result += `#${canonical.subpath.split("/").filter(Boolean).map(encode).join("/")}`;
    }
    return result;
}
/**
 * Returns the canonical form of a PURL string.
 * Applies recommended remediations such as lowercasing qualifier keys.
 */
function normalizePurl(value) {
    return formatPurl(parsePurlInternal(value, { lowercaseQualifierKeys: true }));
}
/** Returns the PURL without version, qualifiers, or subpath: the identity registry rules use. */
function purlIdentity(value) {
    const parsed = typeof value === "string" ? parsePurl(value) : value;
    return formatPurl({
        type: parsed.type,
        ...(parsed.namespace ? { namespace: parsed.namespace } : {}),
        name: parsed.name,
    });
}
//# sourceMappingURL=purl.js.map

/***/ }),

/***/ 31289:
/***/ ((__unused_webpack___webpack_module__, __webpack_exports__, __webpack_require__) => {


// EXPORTS
__webpack_require__.d(__webpack_exports__, {
  Q: () => (/* binding */ DEFAULT_MAX_REVIEW_AGE_DAYS),
  J0: () => (/* binding */ clearRegistryCache),
  rD: () => (/* binding */ lifecycleEventPrecedence),
  mG: () => (/* binding */ validateRegistryV2)
});

// UNUSED EXPORTS: REGISTRY_V2_SCHEMA_VERSION, isIsoDate, legacyRule, lifecycleEvents, loadRegistryRules, registryV2Issues, staleRules, withoutSymbolRules

;// CONCATENATED MODULE: ./node_modules/ebb-legacy/dist/src/domain.js
/* @ts-self-types="./domain.d.ts" */
/**
 * The lifecycle data types: severities, evidence sources, usage matchers, migration guidance and data info.
 * Offing re-exports these from its own `domain.ts`.
 */
const severityValues = ["info", "low", "medium", "high", "critical"];
const sourceLanguageValues = [
    "javascript",
    "typescript",
    "python",
    "go",
    "rust",
    "csharp",
    "java",
    "kotlin",
    "ruby",
    "json",
    "yaml",
    "toml",
    "ini",
    "php",
    "swift",
    "dart",
];
const symbolShapeValues = ["call", "construct", "reference", "method", "option"];
//# sourceMappingURL=domain.js.map
// EXTERNAL MODULE: ./node_modules/ebb-legacy/dist/src/purl.js
var purl = __webpack_require__(62901);
;// CONCATENATED MODULE: ./node_modules/ebb-legacy/dist/src/rule-guards.js
/* @ts-self-types="./rule-guards.d.ts" */

/** Thrown when a registry document is malformed or has the wrong schema version. */
class rule_guards_RegistryValidationError extends Error {
    constructor(message) {
        super(message);
        this.name = "RegistryValidationError";
    }
}
function isRecord(value) {
    return typeof value === "object" && value !== null && !Array.isArray(value);
}
function isNonEmptyString(value) {
    return typeof value === "string" && value.trim().length > 0;
}
/** Narrows an unknown value to reviewed migration guidance with steps and verification. */
function isMigrationGuidance(value) {
    if (!isRecord(value) ||
        !Array.isArray(value.constraints) ||
        value.constraints.length === 0 ||
        !value.constraints.every(isNonEmptyString) ||
        !Array.isArray(value.steps) ||
        value.steps.length === 0 ||
        !Array.isArray(value.verification) ||
        value.verification.length === 0) {
        return false;
    }
    const ids = new Set();
    const validSteps = value.steps.every((step) => {
        if (!isRecord(step) ||
            !isNonEmptyString(step.id) ||
            !isNonEmptyString(step.title) ||
            !isNonEmptyString(step.instructions) ||
            !["declaration", "usages", "all"].includes(step.targets) ||
            ids.has(step.id)) {
            return false;
        }
        ids.add(step.id);
        return true;
    });
    return (validSteps &&
        value.verification.every((command) => isRecord(command) && isNonEmptyString(command.command) && isNonEmptyString(command.purpose)));
}
const SYMBOL_FIELDS = new Set(["kind", "language", "module", "symbol", "shape", "option", "argument", "replacement"]);
const SYMBOL_PATH = /^[A-Za-z_$][\w$]*(?:\.[A-Za-z_$][\w$]*)*$/;
/** Languages the source-usage scanner reads a plain import or require statement for. */
const IMPORT_LANGUAGES = new Set([
    "javascript",
    "typescript",
    "python",
    "go",
    "java",
    "kotlin",
    "rust",
    "csharp",
    "ruby",
    "php",
    "swift",
    "dart",
]);
/** Languages the source-usage scanner reads a call site for; Java and Kotlin bind only through imports. */
const CALL_LANGUAGES = new Set([
    "javascript",
    "typescript",
    "python",
    "go",
    "rust",
    "csharp",
    "ruby",
    "php",
    "swift",
    "dart",
]);
/** Languages the symbol matcher, which reads one expression path, supports. */
const SYMBOL_LANGUAGES = new Set(["javascript", "typescript", "python"]);
function isImportMatcher(value) {
    return IMPORT_LANGUAGES.has(value.language) && isNonEmptyString(value.module);
}
function isCallMatcher(value) {
    return (CALL_LANGUAGES.has(value.language) &&
        isNonEmptyString(value.module) &&
        Array.isArray(value.targets) &&
        value.targets.length > 0 &&
        value.targets.every(isNonEmptyString));
}
function isConfigKeyMatcher(value) {
    return isNonEmptyString(value.key) && (value.valueIncludes === undefined || isNonEmptyString(value.valueIncludes));
}
/** A symbol matcher names exactly its own fields and nothing else. */
function hasOnlySymbolFields(value) {
    return Object.keys(value).every((key) => SYMBOL_FIELDS.has(key));
}
/** Python has no constructors to reach as free functions and always names the receiver of a method. */
function isSymbolShapeForLanguage(value) {
    if (value.shape === "construct")
        return value.language !== "python";
    if (value.shape === "method")
        return value.language === "python";
    return true;
}
/** Only an option-shaped symbol carries an option name, and only a call-shaped one an argument index. */
function isSymbolOptionFieldsForShape(value) {
    if (value.shape === "option")
        return isNonEmptyString(value.option);
    return value.option === undefined && value.argument === undefined;
}
function isSymbolArgument(value) {
    return value === undefined || (Number.isInteger(value) && value >= 0);
}
function isSymbolMatcher(value) {
    if (!hasOnlySymbolFields(value))
        return false;
    if (!SYMBOL_LANGUAGES.has(value.language))
        return false;
    if (value.module !== undefined && !isNonEmptyString(value.module))
        return false;
    if (typeof value.symbol !== "string" || !SYMBOL_PATH.test(value.symbol))
        return false;
    if (!symbolShapeValues.includes(value.shape))
        return false;
    if (!isSymbolShapeForLanguage(value))
        return false;
    if (!isSymbolOptionFieldsForShape(value))
        return false;
    if (!isSymbolArgument(value.argument))
        return false;
    return value.replacement === undefined || isNonEmptyString(value.replacement);
}
/** Narrows an unknown value to one of the supported source-usage matchers. */
function isUsageMatcher(value) {
    if (!isRecord(value) || !sourceLanguageValues.includes(value.language))
        return false;
    if (value.kind === "import")
        return isImportMatcher(value);
    if (value.kind === "call")
        return isCallMatcher(value);
    if (value.kind === "symbol")
        return isSymbolMatcher(value);
    if (value.kind === "config-key")
        return isConfigKeyMatcher(value);
    return false;
}
/**
 * Validates a decoded registry against its definition and returns its rules.
 * @deprecated Import from `@velella/ebb` instead; subpath imports will be removed in 1.0.
 */
function rule_guards_validateRegistry(value, definition) {
    if (!isRecord(value)) {
        throw new rule_guards_RegistryValidationError("Registry must be a JSON object.");
    }
    if (value.schemaVersion !== definition.schemaVersion) {
        throw new rule_guards_RegistryValidationError(`Unsupported registry schema: ${String(value.schemaVersion ?? "missing")}; expected ${definition.schemaVersion}.`);
    }
    if (!Array.isArray(value.rules)) {
        throw new rule_guards_RegistryValidationError("Registry rules must be an array.");
    }
    for (const [index, rule] of value.rules.entries()) {
        if (!definition.isRule(rule)) {
            throw new rule_guards_RegistryValidationError(`Invalid registry rule at index ${index}.`);
        }
    }
    return { schemaVersion: definition.schemaVersion, rules: value.rules };
}
//# sourceMappingURL=rule-guards.js.map
// EXTERNAL MODULE: ./node_modules/ebb-legacy/dist/src/vers.js + 5 modules
var vers = __webpack_require__(8133);
// EXTERNAL MODULE: ./node_modules/ebb-legacy/dist/src/vers/compile.js
var compile = __webpack_require__(28588);
;// CONCATENATED MODULE: ./node_modules/ebb-legacy/dist/src/vers/index.js
/* @ts-self-types="./index.d.ts" */


//# sourceMappingURL=index.js.map
;// CONCATENATED MODULE: ./node_modules/ebb-legacy/dist/src/registry.js
/* @ts-self-types="./registry.d.ts" */




const REGISTRY_V2_SCHEMA_VERSION = "ebb.registry.v2";
/** Review window applied when a registry does not declare `freshness.maxReviewAgeDays`. */
const DEFAULT_MAX_REVIEW_AGE_DAYS = 365;
const lifecycleEvents = [
    "deprecated",
    "end-of-support",
    "end-of-life",
    "removed",
    "scheduled-end-of-life",
];
/**
 * Most serious lifecycle event first. `lookup` uses this for the primary status;
 * `check` maps it to `CheckEvent` for the same. Match sorting (#40) should reuse it.
 */
const lifecycleEventPrecedence = [
    "end-of-life",
    "removed",
    "end-of-support",
    "deprecated",
    "scheduled-end-of-life",
];
const REQUIRES_RUNTIMES = ["node", "python"];
const SLUG = /^[a-z0-9]+(?:-[a-z0-9]+)*$/;
const RULE_ID = /^[a-z0-9]+(?:[.-][a-z0-9]+)*$/;
const EXTENSION = /^x-[a-z0-9]+(?:-[a-z0-9]+)*$/;
const RULE_FIELDS = new Set([
    "id",
    "ecosystem",
    "purl",
    "vers",
    "event",
    "title",
    "summary",
    "severity",
    "replacement",
    "requires",
    "deadline",
    "sources",
    "provenance",
    "migration",
    "usage",
]);
/** Version schemes each PURL type may use. Types not listed accept any registered scheme. */
const SCHEMES_BY_PURL_TYPE = {
    npm: ["npm", "semver"],
    pypi: ["pypi"],
    golang: ["golang", "semver"],
    cargo: ["cargo", "semver"],
    maven: ["maven"],
    nuget: ["nuget"],
    gem: ["gem"],
    composer: ["composer", "semver"],
    github: ["semver"],
};
function registry_isRecord(value) {
    return typeof value === "object" && value !== null && !Array.isArray(value);
}
function registry_isNonEmptyString(value) {
    return typeof value === "string" && value.trim().length > 0;
}
function isExtensionKey(key) {
    return EXTENSION.test(key);
}
/** True for a real calendar date written as YYYY-MM-DD. */
function isIsoDate(value) {
    if (typeof value !== "string" || !/^\d{4}-\d{2}-\d{2}$/.test(value))
        return false;
    const [year, month, day] = value.split("-").map(Number);
    const date = new Date(Date.UTC(year, month - 1, day));
    return date.getUTCFullYear() === year && date.getUTCMonth() === month - 1 && date.getUTCDate() === day;
}
function dayNumber(date) {
    return Date.parse(`${date}T00:00:00Z`) / 86_400_000;
}
/** The rule's id, and its ecosystem when it must match the registry's. */
function identityIssues(rule, problem, ecosystem) {
    if (!registry_isNonEmptyString(rule.id))
        problem("id is required");
    else if (!RULE_ID.test(rule.id))
        problem("id must use lowercase letters, numbers, dots, and hyphens");
    if (!registry_isNonEmptyString(rule.ecosystem) || !SLUG.test(rule.ecosystem)) {
        problem("ecosystem is required and must be a lowercase slug");
    }
    else if (ecosystem !== undefined && rule.ecosystem !== ecosystem) {
        problem(`ecosystem "${rule.ecosystem}" does not match the registry ecosystem "${ecosystem}"`);
    }
}
/** Unknown fields, and extension keys whose value is not an object. */
function fieldKeyIssues(rule, problem) {
    for (const key of Object.keys(rule)) {
        if (!RULE_FIELDS.has(key) && !EXTENSION.test(key))
            problem(`unknown field "${key}"`);
        if (EXTENSION.test(key) && !registry_isRecord(rule[key]))
            problem(`${key} must be an object`);
    }
}
function requiresIssues(requires, problem) {
    if (!registry_isRecord(requires) || Object.keys(requires).length === 0) {
        problem("requires must be an object with at least one runtime");
        return;
    }
    for (const [runtime, minimum] of Object.entries(requires)) {
        if (!REQUIRES_RUNTIMES.includes(runtime))
            problem(`requires has unknown runtime "${runtime}"`);
        else if (typeof minimum !== "string" || !/^\d+(?:\.\d+){0,2}$/.test(minimum)) {
            problem(`requires.${runtime} must be a version such as "18.0.0"`);
        }
    }
}
/** Title, summary, severity, event, replacement, and requires. */
function descriptionIssues(rule, problem) {
    for (const field of ["title", "summary"]) {
        if (!registry_isNonEmptyString(rule[field]))
            problem(`${field} is required`);
    }
    if (!severityValues.includes(rule.severity))
        problem(`severity must be one of ${severityValues.join(", ")}`);
    if (!lifecycleEvents.includes(rule.event))
        problem(`event must be one of ${lifecycleEvents.join(", ")}`);
    if (rule.replacement !== undefined && !registry_isNonEmptyString(rule.replacement)) {
        problem("replacement must be a non-empty string");
    }
    if (rule.requires !== undefined)
        requiresIssues(rule.requires, problem);
}
/** The deadline, and the announced date a scheduled end of life needs (decision 0010). */
function deadlineIssues(rule, problem) {
    if (rule.deadline !== undefined && !isIsoDate(rule.deadline))
        problem("deadline must be a valid date (YYYY-MM-DD)");
    // An announced end of life that has not happened yet: it needs the announced date, and it must not fail a severity gate (decision 0010).
    if (rule.event !== "scheduled-end-of-life")
        return;
    if (rule.deadline === undefined)
        problem("a scheduled-end-of-life rule needs the announced date as its deadline");
    if (rule.severity !== "low")
        problem("a scheduled-end-of-life rule must have severity low");
}
/** Checks the purl and returns its type when it parses, so the version scheme can be matched to it. */
function purlIssues(rule, problem) {
    if (!registry_isNonEmptyString(rule.purl)) {
        problem("purl is required");
        return undefined;
    }
    try {
        const parsed = (0,purl/* parsePurl */.$l)(rule.purl);
        const identity = (0,purl/* purlIdentity */.we)(parsed);
        if (identity !== rule.purl)
            problem(`purl must be canonical and version-less (expected "${identity}")`);
        return parsed.type;
    }
    catch (error) {
        problem(`purl is invalid: ${error.message}`);
        return undefined;
    }
}
function versIssues(rule, problem, purlType) {
    if (!registry_isNonEmptyString(rule.vers)) {
        problem("vers is required");
        return;
    }
    try {
        const range = (0,vers/* parseVers */.OJ)(rule.vers);
        (0,vers/* versionScheme */.U1)(range.scheme);
        (0,vers/* validateVersVersions */.UT)(range);
        const allowed = purlType ? SCHEMES_BY_PURL_TYPE[purlType] : undefined;
        if (allowed && !allowed.includes(range.scheme)) {
            problem(`vers scheme "${range.scheme}" does not fit purl type "${purlType}" (use ${allowed.join(" or ")})`);
        }
    }
    catch (error) {
        problem(`vers is invalid: ${error.message}`);
    }
}
function sourceIssues(source, sourceIndex, problem) {
    if (!registry_isRecord(source) || !registry_isNonEmptyString(source.title))
        problem(`sources[${sourceIndex}].title is required`);
    if (!registry_isRecord(source) || !registry_isNonEmptyString(source.url) || !/^https:\/\/\S+$/.test(source.url)) {
        problem(`sources[${sourceIndex}].url must be an https URL`);
    }
    if (!registry_isRecord(source) || source.accessedAt === undefined) {
        problem(`sources[${sourceIndex}].accessedAt is required (YYYY-MM-DD)`);
    }
    else if (!isIsoDate(source.accessedAt)) {
        problem(`sources[${sourceIndex}].accessedAt must be a valid date (YYYY-MM-DD)`);
    }
}
function sourcesIssues(rule, problem) {
    if (!Array.isArray(rule.sources) || rule.sources.length === 0) {
        problem("sources must list at least one authoritative source");
        return;
    }
    rule.sources.forEach((source, sourceIndex) => sourceIssues(source, sourceIndex, problem));
}
function provenanceIssues(rule, problem) {
    if (!registry_isRecord(rule.provenance)) {
        problem("provenance is required");
        return;
    }
    const { observedAt, reviewedAt, reviewer, importer } = rule.provenance;
    if (observedAt === undefined)
        problem("provenance.observedAt is required");
    else if (!isIsoDate(observedAt))
        problem("provenance.observedAt must be a valid date (YYYY-MM-DD)");
    if (reviewedAt === undefined)
        problem("provenance.reviewedAt is required");
    else if (!isIsoDate(reviewedAt))
        problem("provenance.reviewedAt must be a valid date (YYYY-MM-DD)");
    if (isIsoDate(observedAt) && isIsoDate(reviewedAt) && dayNumber(reviewedAt) < dayNumber(observedAt)) {
        problem("provenance.reviewedAt must not be earlier than provenance.observedAt");
    }
    if (!registry_isNonEmptyString(reviewer))
        problem("provenance.reviewer is required");
    if (importer !== undefined && !registry_isNonEmptyString(importer))
        problem("provenance.importer must be a non-empty string");
}
function ruleIssues(rule, index, ecosystem) {
    if (!registry_isRecord(rule))
        return [`rules[${index}]: must be an object`];
    const name = registry_isNonEmptyString(rule.id) ? `rule "${rule.id}"` : `rules[${index}]`;
    const issues = [];
    const problem = (message) => {
        issues.push(`${name}: ${message}`);
    };
    identityIssues(rule, problem, ecosystem);
    fieldKeyIssues(rule, problem);
    descriptionIssues(rule, problem);
    deadlineIssues(rule, problem);
    versIssues(rule, problem, purlIssues(rule, problem));
    sourcesIssues(rule, problem);
    provenanceIssues(rule, problem);
    if (rule.migration !== undefined && !isMigrationGuidance(rule.migration)) {
        problem("migration is not valid migration guidance");
    }
    if (rule.usage !== undefined && (!Array.isArray(rule.usage) || !rule.usage.every(isUsageMatcher))) {
        problem("usage must be a list of valid usage matchers");
    }
    return issues;
}
/** Lists every problem in a v2 registry, or an empty array when it is valid. Never throws. */
function registryV2Issues(value) {
    if (!registry_isRecord(value))
        return ["registry must be a JSON object"];
    const issues = [];
    if (value.schemaVersion !== REGISTRY_V2_SCHEMA_VERSION) {
        issues.push(`schemaVersion must be "${REGISTRY_V2_SCHEMA_VERSION}", found "${String(value.schemaVersion ?? "missing")}"`);
    }
    const ecosystem = registry_isNonEmptyString(value.ecosystem) && SLUG.test(value.ecosystem) ? value.ecosystem : undefined;
    if (!ecosystem)
        issues.push("ecosystem is required and must be a lowercase slug");
    if (value.freshness !== undefined) {
        const days = registry_isRecord(value.freshness) ? value.freshness.maxReviewAgeDays : undefined;
        if (typeof days !== "number" || !Number.isInteger(days) || days < 1) {
            issues.push("freshness.maxReviewAgeDays must be a positive integer");
        }
    }
    for (const key of Object.keys(value)) {
        if (!["schemaVersion", "ecosystem", "freshness", "rules"].includes(key))
            issues.push(`unknown field "${key}"`);
    }
    if (!Array.isArray(value.rules)) {
        issues.push("rules must be an array");
        return issues;
    }
    const seen = new Set();
    value.rules.forEach((rule, index) => {
        issues.push(...ruleIssues(rule, index, ecosystem));
        const id = registry_isRecord(rule) ? rule.id : undefined;
        if (registry_isNonEmptyString(id)) {
            if (seen.has(id))
                issues.push(`rule "${id}": id is duplicated`);
            seen.add(id);
        }
    });
    return issues;
}
const validatedRegistries = new WeakMap();
let stringRegistryCache = new Map();
/** Clears cached parsed and validated registries. */
function clearRegistryCache() {
    stringRegistryCache.clear();
}
/**
 * Validates a v2 registry and throws one error that lists every problem found.
 * Reuses previously validated results across repeated calls for the same object or string.
 * @deprecated Import from `@velella/ebb` instead; subpath imports will be removed in 1.0.
 */
function validateRegistryV2(value) {
    if (typeof value === "string") {
        const cached = stringRegistryCache.get(value);
        if (cached !== undefined)
            return cached;
        let parsed;
        try {
            parsed = JSON.parse(value);
        }
        catch {
            throw new rule_guards_RegistryValidationError("Invalid registry: not valid JSON");
        }
        const validated = validateRegistryV2(parsed);
        stringRegistryCache.set(value, validated);
        return validated;
    }
    if (typeof value === "object" && value !== null) {
        const cached = validatedRegistries.get(value);
        if (cached !== undefined)
            return cached;
    }
    const issues = registryV2Issues(value);
    if (issues.length > 0) {
        const shown = issues.slice(0, 20).map((issue) => `- ${issue}`);
        if (issues.length > 20)
            shown.push(`- … and ${issues.length - 20} more`);
        throw new rule_guards_RegistryValidationError(`Invalid registry (${issues.length} problem${issues.length === 1 ? "" : "s"}):\n${shown.join("\n")}`);
    }
    const registry = value;
    if (typeof value === "object" && value !== null) {
        validatedRegistries.set(value, registry);
    }
    return registry;
}
/**
 * Rules whose last review is older than the registry's review window.
 * Scans never call this; maintainer tooling and scheduled checks do, so scans stay deterministic.
 */
function staleRules(registry, now) {
    const maxReviewAgeDays = registry.freshness?.maxReviewAgeDays ?? DEFAULT_MAX_REVIEW_AGE_DAYS;
    const today = Math.floor(now.getTime() / 86_400_000);
    return registry.rules
        .map((rule) => ({
        ruleId: rule.id,
        reviewedAt: rule.provenance.reviewedAt,
        ageDays: today - dayNumber(rule.provenance.reviewedAt),
        maxReviewAgeDays,
    }))
        .filter((entry) => entry.ageDays > maxReviewAgeDays);
}
const V2_ONLY_FIELDS = new Set(["purl", "vers", "event", "provenance"]);
/**
 * A v2 rule seen through the shape detectors already consume: v2-only identity and provenance
 * fields are dropped, and the `x-<ecosystem>` hints are merged in. A rule migrated from v1 therefore
 * looks exactly like it did before, which keeps scan output unchanged.
 */
function legacyRule(rule) {
    const view = {};
    for (const [key, value] of Object.entries(rule)) {
        if (V2_ONLY_FIELDS.has(key) || EXTENSION.test(key))
            continue;
        view[key] = value;
    }
    const hintKey = `x-${rule.ecosystem}`;
    const hints = isExtensionKey(hintKey) ? rule[hintKey] : undefined;
    return registry_isRecord(hints) ? { ...view, ...hints } : view;
}
/**
 * Loads a registry file that is either the detector's own v1 format or the shared v2 format.
 * Both produce the detector's rule type, so a registry can move to v2 without changing the detector.
 */
function loadRegistryRules(value, definition) {
    if (registry_isRecord(value) && value.schemaVersion === REGISTRY_V2_SCHEMA_VERSION) {
        const registry = validateRegistryV2(value);
        const rules = registry.rules.map((rule) => {
            const view = legacyRule(rule);
            if (!definition.isRule(view)) {
                throw new RegistryValidationError(`Invalid registry rule "${rule.id}": it does not have the fields this detector reads. Check its "x-${rule.ecosystem}" hints.`);
            }
            return view;
        });
        return { schemaVersion: REGISTRY_V2_SCHEMA_VERSION, rules };
    }
    if (registry_isRecord(value) && value.schemaVersion !== definition.schemaVersion && value.schemaVersion !== undefined) {
        throw new RegistryValidationError(`Unsupported registry schema: ${String(value.schemaVersion)}; expected ${definition.schemaVersion} or ${REGISTRY_V2_SCHEMA_VERSION}.`);
    }
    return validateRegistry(value, definition);
}
/**
 * Symbol-level rules (a `usage` entry of kind `symbol`) are read by parser-backed usage analysis. They carry no
 * `major` or package hint, so a detector's rule readers would reject them; detectors read the registry through this function to leave them out.
 */
function withoutSymbolRules(data) {
    if (typeof data !== "object" || data === null || !("rules" in data) || !Array.isArray(data.rules))
        return data;
    const isSymbolRule = (rule) => typeof rule === "object" &&
        rule !== null &&
        "usage" in rule &&
        Array.isArray(rule.usage) &&
        rule.usage.some((matcher) => typeof matcher === "object" && matcher !== null && "kind" in matcher && matcher.kind === "symbol");
    return {
        ...data,
        rules: data.rules.filter((rule) => !isSymbolRule(rule)),
    };
}
//# sourceMappingURL=registry.js.map

/***/ }),

/***/ 28993:
/***/ ((__unused_webpack___webpack_module__, __webpack_exports__, __webpack_require__) => {

/* harmony export */ __webpack_require__.d(__webpack_exports__, {
/* harmony export */   m: () => (/* binding */ required)
/* harmony export */ });
/* harmony import */ var _errors_js__WEBPACK_IMPORTED_MODULE_0__ = __webpack_require__(4655);
/* @ts-self-types="./required.d.ts" */

/**
 * A value the surrounding parse requires; checked instead of asserted with `!`.
 * @deprecated Import from `@velella/ebb` instead; subpath imports will be removed in 1.0.
 */
function required(value, what) {
    if (value === undefined)
        throw new _errors_js__WEBPACK_IMPORTED_MODULE_0__/* .EbbError */ .e3("internal", `missing ${what}`);
    return value;
}
//# sourceMappingURL=required.js.map

/***/ }),

/***/ 8133:
/***/ ((__unused_webpack___webpack_module__, __webpack_exports__, __webpack_require__) => {


// EXPORTS
__webpack_require__.d(__webpack_exports__, {
  OJ: () => (/* binding */ parseVers),
  B: () => (/* binding */ parseVersLenient),
  UT: () => (/* binding */ validateVersVersions),
  K$: () => (/* binding */ versContains),
  U1: () => (/* binding */ versionScheme)
});

// UNUSED EXPORTS: SUPPORTED_SCHEMES, VersError, formatVers, hasVersionScheme, intdotScheme, normalizeVers, registerVersionScheme

// EXTERNAL MODULE: ./node_modules/ebb-legacy/dist/src/required.js
var required = __webpack_require__(28993);
// EXTERNAL MODULE: ./node_modules/ebb-legacy/dist/src/vers/errors.js
var errors = __webpack_require__(63938);
;// CONCATENATED MODULE: ./node_modules/ebb-legacy/dist/src/vers/gem.js
/* @ts-self-types="./gem.d.ts" */

// A port of Gem::Version#<=> (RubyGems 3).
const VALID = /^\s*([0-9]+(?:\.[0-9a-zA-Z]+)*(?:-[0-9A-Za-z-]+(?:\.[0-9A-Za-z-]+)*)?)?\s*$/;
function segments(value) {
    const match = VALID.exec(value);
    if (!match || !match[1])
        throw new errors/* VersError */.f(`Invalid RubyGems version "${value}".`);
    const dotted = match[1].replace(/-/g, ".pre.");
    return (dotted.match(/[0-9]+|[a-z]+/gi) ?? []).map((part) => (/^\d+$/.test(part) ? BigInt(part) : part));
}
// Trailing zeros are dropped from the numeric part and from the pre-release part separately.
function canonical(parts) {
    const firstString = parts.findIndex((part) => typeof part === "string");
    const numeric = firstString === -1 ? parts : parts.slice(0, firstString);
    const rest = firstString === -1 ? [] : parts.slice(firstString);
    const trim = (list) => {
        const copy = [...list];
        while (copy.length > 0 && copy[copy.length - 1] === 0n)
            copy.pop();
        return copy;
    };
    return [...trim(numeric), ...trim(rest)];
}
/**
 * RubyGems version ordering for gems; any version with a letter is a pre-release and sorts before its release.
 * @deprecated Import from `@velella/ebb` instead; subpath imports will be removed in 1.0.
 */
const gemScheme = {
    names: ["gem"],
    compare(left, right) {
        const a = segments(left);
        const b = segments(right);
        // Equality uses canonical segments; ordering uses the raw segments, as Gem::Version#<=> does.
        const ca = canonical(a);
        const cb = canonical(b);
        if (ca.length === cb.length && ca.every((part, index) => part === cb[index]))
            return 0;
        for (let index = 0; index < Math.max(a.length, b.length); index++) {
            const x = a[index] ?? 0n;
            const y = b[index] ?? 0n;
            if (x === y)
                continue;
            if (typeof x === "string" && typeof y === "bigint")
                return -1;
            if (typeof x === "bigint" && typeof y === "string")
                return 1;
            return x < y ? -1 : 1;
        }
        return 0;
    },
};
//# sourceMappingURL=gem.js.map
;// CONCATENATED MODULE: ./node_modules/ebb-legacy/dist/src/vers/maven.js
/* @ts-self-types="./maven.d.ts" */


// A port of Maven 3.9 org.apache.maven.artifact.versioning.ComparableVersion, checked against the VERS maven vectors.
const QUALIFIERS = ["alpha", "beta", "milestone", "rc", "snapshot", "", "sp"];
const ALIASES = { ga: "", final: "", release: "", cr: "rc" };
const RELEASE_INDEX = String(QUALIFIERS.indexOf(""));
class IntItem {
    value;
    kind = "int";
    constructor(value) {
        this.value = value;
    }
    isNull() {
        return this.value === 0n;
    }
    compareTo(other) {
        if (other === null)
            return this.value === 0n ? 0 : 1;
        if (other.kind === "int")
            return this.value === other.value ? 0 : this.value < other.value ? -1 : 1;
        return 1;
    }
}
function comparableQualifier(qualifier) {
    const index = QUALIFIERS.indexOf(qualifier);
    return index === -1 ? `${QUALIFIERS.length}-${qualifier}` : String(index);
}
function compareStrings(left, right) {
    return left === right ? 0 : left < right ? -1 : 1;
}
class StringItem {
    kind = "string";
    value;
    constructor(value, followedByDigit) {
        if (followedByDigit && value.length === 1) {
            value = value === "a" ? "alpha" : value === "b" ? "beta" : value === "m" ? "milestone" : value;
        }
        this.value = ALIASES[value] ?? value;
    }
    isNull() {
        return comparableQualifier(this.value) === RELEASE_INDEX;
    }
    compareTo(other) {
        if (other === null)
            return compareStrings(comparableQualifier(this.value), RELEASE_INDEX);
        switch (other.kind) {
            case "int":
                return -1;
            case "string":
                return compareStrings(comparableQualifier(this.value), comparableQualifier(other.value));
            case "combination": {
                const result = this.compareTo(other.stringPart);
                return result === 0 ? -1 : result;
            }
            case "list":
                return -1;
        }
    }
}
class CombinationItem {
    kind = "combination";
    stringPart;
    digitPart;
    constructor(value) {
        const index = value.search(/\d/);
        this.stringPart = new StringItem(value.slice(0, index), true);
        this.digitPart = new IntItem(BigInt(value.slice(index)));
    }
    isNull() {
        return false;
    }
    compareTo(other) {
        if (other === null)
            return this.stringPart.compareTo(null);
        switch (other.kind) {
            case "int":
                return -1;
            case "string": {
                const result = this.stringPart.compareTo(other);
                return result === 0 ? 1 : result;
            }
            case "list":
                return -1;
            case "combination": {
                const result = this.stringPart.compareTo(other.stringPart);
                return result === 0 ? this.digitPart.compareTo(other.digitPart) : result;
            }
        }
    }
}
class ListItem {
    fromTrailingDot;
    kind = "list";
    items = [];
    /** True when this list holds a trailing ".X" qualifier, which keeps preceding zeros (2.0.a != 2-a). */
    constructor(fromTrailingDot = false) {
        this.fromTrailingDot = fromTrailingDot;
    }
    isNull() {
        return this.items.length === 0;
    }
    normalize() {
        for (let index = this.items.length - 1; index >= 0; index--) {
            const item = (0,required/* required */.m)(this.items[index], "the item");
            if (!item.isNull())
                continue;
            const next = this.items[index + 1];
            if (index === this.items.length - 1 || next?.kind === "string") {
                this.items.splice(index, 1);
            }
            else if (next?.kind === "list" && !next.fromTrailingDot) {
                const first = next.items[0];
                if (first?.kind === "combination" || first?.kind === "string")
                    this.items.splice(index, 1);
            }
        }
    }
    compareTo(other) {
        if (other === null) {
            for (const item of this.items) {
                const result = item.compareTo(null);
                if (result !== 0)
                    return result;
            }
            return 0;
        }
        switch (other.kind) {
            case "int":
                return -1;
            case "string":
            case "combination":
                return 1;
            case "list": {
                const length = Math.max(this.items.length, other.items.length);
                for (let index = 0; index < length; index++) {
                    const left = this.items[index] ?? null;
                    const right = other.items[index] ?? null;
                    const result = left === null ? (right === null ? 0 : -1 * right.compareTo(left)) : left.compareTo(right);
                    if (result !== 0)
                        return result;
                }
                return 0;
            }
        }
    }
}
function parseItem(isCombination, isDigit, buffer) {
    if (isCombination)
        return new CombinationItem(buffer.replace(/-/g, ""));
    if (isDigit)
        return new IntItem(BigInt(buffer));
    return new StringItem(buffer, false);
}
/** Walks a lowercased version one character at a time, building nested lists the way ComparableVersion does. */
class VersionScanner {
    version;
    root = new ListItem();
    list = this.root;
    stack = [this.root];
    isDigit = false;
    isCombination = false;
    start = 0;
    constructor(version) {
        this.version = version;
    }
    scan() {
        for (let index = 0; index < this.version.length; index++)
            this.visit(index);
        this.finish();
        while (this.stack.length > 0)
            (0,required/* required */.m)(this.stack.pop(), "the stacked list").normalize();
        return this.root;
    }
    visit(index) {
        const character = this.version.charAt(index);
        if (character === ".")
            this.endAtDot(index);
        else if (character === "-")
            this.endAtDash(index);
        else if (character >= "0" && character <= "9")
            this.visitDigit(index);
        else
            this.visitLetter(index);
    }
    /** The pending buffer, from the last boundary up to (not including) `end`. */
    pendingItem(end) {
        return parseItem(this.isCombination, this.isDigit, this.version.slice(this.start, end));
    }
    push(fromTrailingDot = false) {
        const next = new ListItem(fromTrailingDot);
        this.list.items.push(next);
        this.list = next;
        this.stack.push(next);
    }
    endAtDot(index) {
        this.list.items.push(index === this.start ? new IntItem(0n) : this.pendingItem(index));
        this.isCombination = false;
        this.start = index + 1;
    }
    endAtDash(index) {
        if (index === this.start) {
            this.list.items.push(new IntItem(0n));
        }
        else if (this.isLetterDashDigit(index)) {
            // X-1 is treated as X1.
            this.isCombination = true;
            return;
        }
        else {
            this.list.items.push(this.pendingItem(index));
        }
        this.start = index + 1;
        if (this.list.items.length > 0)
            this.push();
        this.isCombination = false;
    }
    /** A dash inside letters that is followed by a digit, such as the dash in "x-1". */
    isLetterDashDigit(index) {
        return !this.isDigit && index !== this.version.length - 1 && /\d/.test(this.version.charAt(index + 1));
    }
    visitDigit(index) {
        if (!this.isDigit && index > this.start) {
            // X1
            this.isCombination = true;
            if (this.list.items.length > 0)
                this.push();
        }
        this.isDigit = true;
    }
    visitLetter(index) {
        if (this.isDigit && index > this.start) {
            this.list.items.push(parseItem(this.isCombination, true, this.version.slice(this.start, index)));
            this.start = index;
            this.push();
            this.isCombination = false;
        }
        this.isDigit = false;
    }
    finish() {
        if (this.version.length <= this.start)
            return;
        // 1.0.0.X1 < 1.0.0-X2: treat .X as -X for any string qualifier X.
        if (!this.isDigit && this.list.items.length > 0)
            this.push(this.version.charAt(this.start - 1) === ".");
        this.list.items.push(parseItem(this.isCombination, this.isDigit, this.version.slice(this.start)));
    }
}
function parse(input) {
    if (!input || /\s/.test(input))
        throw new errors/* VersError */.f(`Invalid Maven version "${input}".`);
    return new VersionScanner(input.toLowerCase()).scan();
}
/**
 * Maven ComparableVersion ordering for Java and Kotlin artifacts.
 * @deprecated Import from `@velella/ebb` instead; subpath imports will be removed in 1.0.
 */
const mavenScheme = {
    names: ["maven"],
    compare(left, right) {
        return parse(left).compareTo(parse(right));
    },
};
//# sourceMappingURL=maven.js.map
;// CONCATENATED MODULE: ./node_modules/ebb-legacy/dist/src/vers/nuget.js
/* @ts-self-types="./nuget.d.ts" */


const PATTERN = /^\s*v?(\d+)(?:\.(\d+))?(?:\.(\d+))?(?:\.(\d+))?(?:-([0-9A-Za-z-]+(?:\.[0-9A-Za-z-]+)*))?(?:\+[0-9A-Za-z-]+(?:\.[0-9A-Za-z-]+)*)?\s*$/;
function nuget_parse(value) {
    const match = PATTERN.exec(value);
    if (!match)
        throw new errors/* VersError */.f(`Invalid NuGet version "${value}".`);
    const [, major, minor, patch, revision, release] = match;
    return {
        numbers: [BigInt((0,required/* required */.m)(major, "the major")), BigInt(minor ?? 0), BigInt(patch ?? 0), BigInt(revision ?? 0)],
        release: release ? release.split(".") : [],
    };
}
function compareIdentifier(left, right) {
    const leftNumeric = /^\d+$/.test(left);
    const rightNumeric = /^\d+$/.test(right);
    if (leftNumeric && rightNumeric) {
        const difference = BigInt(left) - BigInt(right);
        return difference === 0n ? 0 : difference < 0n ? -1 : 1;
    }
    if (leftNumeric)
        return -1;
    if (rightNumeric)
        return 1;
    const a = left.toLowerCase();
    const b = right.toLowerCase();
    return a === b ? 0 : a < b ? -1 : 1;
}
/**
 * NuGet version ordering: four numeric parts, SemVer 2.0 pre-release rules, case-insensitive labels, build metadata ignored.
 * @deprecated Import from `@velella/ebb` instead; subpath imports will be removed in 1.0.
 */
const nugetScheme = {
    names: ["nuget"],
    compare(left, right) {
        const a = nuget_parse(left);
        const b = nuget_parse(right);
        for (let index = 0; index < 4; index++) {
            const difference = (0,required/* required */.m)(a.numbers[index], "the number") - (0,required/* required */.m)(b.numbers[index], "the number");
            if (difference !== 0n)
                return difference < 0n ? -1 : 1;
        }
        if (a.release.length === 0 || b.release.length === 0) {
            return a.release.length === b.release.length ? 0 : a.release.length === 0 ? 1 : -1;
        }
        for (let index = 0; index < Math.max(a.release.length, b.release.length); index++) {
            const x = a.release[index];
            const y = b.release[index];
            if (x === undefined || y === undefined)
                return x === y ? 0 : x === undefined ? -1 : 1;
            const result = compareIdentifier(x, y);
            if (result !== 0)
                return result;
        }
        return 0;
    },
};
//# sourceMappingURL=nuget.js.map
;// CONCATENATED MODULE: ./node_modules/ebb-legacy/dist/src/vers/pep440.js
/* @ts-self-types="./pep440.d.ts" */


// PEP 440 version pattern, as used by the reference `packaging` implementation.
const pep440_PATTERN = new RegExp("^\\s*v?" +
    "(?:(?<epoch>[0-9]+)!)?" +
    "(?<release>[0-9]+(?:\\.[0-9]+)*)" +
    "(?<pre>[-_.]?(?<preL>alpha|a|beta|b|preview|pre|c|rc)[-_.]?(?<preN>[0-9]+)?)?" +
    "(?<post>(?:-(?<postN1>[0-9]+))|(?:[-_.]?(?<postL>post|rev|r)[-_.]?(?<postN2>[0-9]+)?))?" +
    "(?<dev>[-_.]?(?<devL>dev)[-_.]?(?<devN>[0-9]+)?)?" +
    "(?:\\+(?<local>[a-z0-9]+(?:[-_.][a-z0-9]+)*))?\\s*$", "i");
const NEGATIVE = Number.NEGATIVE_INFINITY;
const POSITIVE = Number.POSITIVE_INFINITY;
const PRE_ORDER = { a: 0, b: 1, rc: 2 };
function normalizePre(letter) {
    const lower = letter.toLowerCase();
    if (lower === "alpha")
        return "a";
    if (lower === "beta")
        return "b";
    if (["c", "pre", "preview"].includes(lower))
        return "rc";
    return lower;
}
function key(value) {
    const match = pep440_PATTERN.exec(value);
    const groups = match?.groups;
    if (!groups)
        throw new errors/* VersError */.f(`Invalid PEP 440 version "${value}".`);
    const release = (0,required/* required */.m)(groups.release, "the release").split(".").map(Number);
    while (release.length > 1 && release[release.length - 1] === 0)
        release.pop();
    const hasPre = groups.preL !== undefined;
    const hasPost = groups.post !== undefined;
    const hasDev = groups.devL !== undefined;
    const pre = hasPre
        ? [(0,required/* required */.m)(PRE_ORDER[normalizePre((0,required/* required */.m)(groups.preL, "pre letter"))], "the pre"), Number(groups.preN ?? 0)]
        : !hasPost && hasDev
            ? NEGATIVE
            : POSITIVE;
    const post = hasPost ? Number(groups.postN1 ?? groups.postN2 ?? 0) : NEGATIVE;
    const dev = hasDev ? Number(groups.devN ?? 0) : POSITIVE;
    const local = groups.local
        ? groups.local
            .toLowerCase()
            .split(/[-_.]/)
            .map((segment) => (/^[0-9]+$/.test(segment) ? Number(segment) : segment))
        : null;
    return { epoch: Number(groups.epoch ?? 0), release, pre, post, dev, local };
}
function compareNumbers(left, right) {
    return left === right ? 0 : left < right ? -1 : 1;
}
function compareRelease(left, right) {
    for (let index = 0; index < Math.max(left.length, right.length); index++) {
        const difference = compareNumbers(left[index] ?? 0, right[index] ?? 0);
        if (difference !== 0)
            return difference;
    }
    return 0;
}
function comparePre(left, right) {
    if (typeof left === "number" || typeof right === "number") {
        const a = typeof left === "number" ? left : 0;
        const b = typeof right === "number" ? right : 0;
        return compareNumbers(a, b);
    }
    return compareNumbers(left[0], right[0]) || compareNumbers(left[1], right[1]);
}
// Numeric segments sort after alphanumeric ones; two alphanumeric segments compare as strings.
function compareLocalSegment(a, b) {
    if (typeof a === "number" && typeof b === "number")
        return compareNumbers(a, b);
    if (typeof a === "number")
        return 1;
    if (typeof b === "number")
        return -1;
    return a === b ? 0 : a < b ? -1 : 1;
}
// Local versions: an absent label sorts first, and a label that runs out before the other sorts first.
function compareLocal(left, right) {
    if (left === null || right === null)
        return left === right ? 0 : left === null ? -1 : 1;
    for (let index = 0; index < Math.max(left.length, right.length); index++) {
        const a = left[index];
        const b = right[index];
        if (a === undefined || b === undefined)
            return a === b ? 0 : a === undefined ? -1 : 1;
        const difference = compareLocalSegment(a, b);
        if (difference !== 0)
            return difference;
    }
    return 0;
}
/**
 * PEP 440 ordering for Python packages and runtimes.
 * @deprecated Import from `@velella/ebb` instead; subpath imports will be removed in 1.0.
 */
const pep440Scheme = {
    names: ["pypi"],
    compare(left, right) {
        const a = key(left);
        const b = key(right);
        return (compareNumbers(a.epoch, b.epoch) ||
            compareRelease(a.release, b.release) ||
            comparePre(a.pre, b.pre) ||
            compareNumbers(a.post, b.post) ||
            compareNumbers(a.dev, b.dev) ||
            compareLocal(a.local, b.local));
    },
};
//# sourceMappingURL=pep440.js.map
// EXTERNAL MODULE: ./node_modules/ebb-legacy/dist/src/vers/semver.js
var semver = __webpack_require__(66953);
;// CONCATENATED MODULE: ./node_modules/ebb-legacy/dist/src/vers/schemes.js
/* @ts-self-types="./schemes.d.ts" */






/** The spec's `intdot` scheme: dot-separated integers; anything after the first other character is ignored. */
const intdotScheme = {
    names: ["intdot"],
    compare(left, right) {
        const segments = (value) => {
            const prefix = /^[0-9.]*/.exec(value)?.[0] ?? "";
            if (!/^\d/.test(prefix))
                throw new errors/* VersError */.f(`Invalid intdot version "${value}".`);
            return prefix
                .split(".")
                .filter(Boolean)
                .map((segment) => BigInt(segment));
        };
        const a = segments(left);
        const b = segments(right);
        for (let index = 0; index < Math.max(a.length, b.length); index++) {
            const difference = (a[index] ?? 0n) - (b[index] ?? 0n);
            if (difference !== 0n)
                return difference < 0n ? -1 : 1;
        }
        return 0;
    },
};
/** All VERS schemes supported by Ebb, keyed by canonical scheme name. */
const SUPPORTED_SCHEMES = Object.freeze({
    intdot: intdotScheme,
    semver: semver/* semverScheme */.IQ,
    npm: semver/* semverScheme */.IQ,
    cargo: semver/* semverScheme */.IQ,
    golang: semver/* semverScheme */.IQ,
    composer: semver/* semverScheme */.IQ,
    pypi: pep440Scheme,
    maven: mavenScheme,
    nuget: nugetScheme,
    gem: gemScheme,
});
//# sourceMappingURL=schemes.js.map
;// CONCATENATED MODULE: ./node_modules/ebb-legacy/dist/src/vers.js
/* @ts-self-types="./vers.d.ts" */
/**
 * VERS version range parsing and containment.
 * https://github.com/package-url/vers-spec
 */





const schemes = new Map(Object.entries(SUPPORTED_SCHEMES));
function registerVersionScheme(scheme) {
    for (const name of scheme.names)
        schemes.set(name.toLowerCase(), scheme);
}
function versionScheme(name) {
    const scheme = schemes.get(name.toLowerCase());
    if (!scheme)
        throw new errors/* VersError */.f(`Unsupported VERS scheme "${name}".`);
    return scheme;
}
function hasVersionScheme(name) {
    return schemes.has(name.toLowerCase());
}
const isLower = (comparator) => comparator === ">" || comparator === ">=";
const isUpper = (comparator) => comparator === "<" || comparator === "<=";
const NON_SPACE_WHITESPACE = /[^\S ]/;
const LOWERCASE_PERCENT_HEX = /%(?:[a-f][0-9A-Fa-f]|[0-9A-Fa-f][a-f])/;
const RESERVED_VERSION_CHAR = /[><=!*]/;
function parseConstraint(raw, canonical) {
    let comparator = "=";
    let encoded = raw;
    for (const candidate of [">=", "<=", "!=", "<", ">"]) {
        if (raw.startsWith(candidate)) {
            comparator = candidate;
            encoded = raw.slice(candidate.length);
            break;
        }
    }
    if (comparator === "=" && raw.startsWith("=")) {
        if (canonical)
            throw new errors/* VersError */.f("non-canonical VERS: explicit equality comparator is not permitted");
        encoded = raw.replace(/^=+/, "");
    }
    if (!canonical)
        encoded = encoded.trimStart();
    if (!encoded)
        throw new errors/* VersError */.f(`Missing version in constraint "${raw}".`);
    if (canonical && RESERVED_VERSION_CHAR.test(encoded)) {
        throw new errors/* VersError */.f(`non-canonical VERS: unencoded reserved character in version "${raw}"`);
    }
    if (encoded.includes("*")) {
        throw new errors/* VersError */.f(`"*" must be the only constraint: ${raw}`);
    }
    let version;
    try {
        version = decodeURIComponent(encoded);
    }
    catch {
        throw new errors/* VersError */.f(`non-canonical VERS: invalid percent-encoding in version "${raw}"`);
    }
    if (canonical && LOWERCASE_PERCENT_HEX.test(encoded)) {
        throw new errors/* VersError */.f(`non-canonical VERS: percent-encoding in version is not canonical "${raw}"`);
    }
    if (NON_SPACE_WHITESPACE.test(version)) {
        throw new errors/* VersError */.f("non-canonical VERS: whitespace is not permitted");
    }
    return { comparator, version };
}
function validateSequence(constraints, value) {
    const withoutNotEqual = constraints.filter((constraint) => constraint.comparator !== "!=");
    for (let index = 0; index < withoutNotEqual.length - 1; index++) {
        const current = (0,required/* required */.m)(withoutNotEqual[index], "the constraint").comparator;
        const next = (0,required/* required */.m)(withoutNotEqual[index + 1], "the following constraint").comparator;
        if (current === "=" && isUpper(next)) {
            throw new errors/* VersError */.f(`Invalid VERS: an equality constraint cannot be followed by an upper bound: ${value}`);
        }
    }
    const bounds = withoutNotEqual.filter((constraint) => constraint.comparator !== "=");
    for (let index = 0; index < bounds.length - 1; index++) {
        const current = (0,required/* required */.m)(bounds[index], "the bound").comparator;
        const next = (0,required/* required */.m)(bounds[index + 1], "the following bound").comparator;
        if ((isLower(current) && isLower(next)) || (isUpper(current) && isUpper(next))) {
            throw new errors/* VersError */.f(`Invalid VERS: bounds must alternate between lower and upper: ${value}`);
        }
    }
}
const SCHEME_PATTERN = /^[a-z][a-z0-9.+-]*$/;
/** Applies the whitespace rule of the requested form: canonical forbids it, lenient trims outer whitespace. */
function versText(value, canonical) {
    if (canonical && /\s/.test(value))
        throw new errors/* VersError */.f("non-canonical VERS: whitespace is not permitted");
    return canonical ? value : value.trim();
}
/** Splits `text` into the scheme and the raw constraint body, rejecting the malformed prefix forms. */
function splitVers(text, value, canonical) {
    if (canonical ? !text.startsWith("vers:") : !/^vers:/i.test(text)) {
        throw new errors/* VersError */.f(`VERS must start with "vers:": ${value}`);
    }
    const slash = text.indexOf("/");
    if (slash < 0) {
        const rest = text.slice(5);
        if (!rest)
            throw new errors/* VersError */.f(`VERS is missing a scheme: ${value}`);
        if (!SCHEME_PATTERN.test(rest.toLowerCase()))
            throw new errors/* VersError */.f(`Invalid VERS scheme "${rest}".`);
        throw new errors/* VersError */.f(`VERS is missing constraints: ${value}`);
    }
    const rawScheme = text.slice(5, slash);
    if (!rawScheme)
        throw new errors/* VersError */.f(`VERS is missing a scheme: ${value}`);
    const scheme = rawScheme.toLowerCase();
    if (!SCHEME_PATTERN.test(scheme))
        throw new errors/* VersError */.f(`Invalid VERS scheme "${rawScheme}".`);
    if (canonical && rawScheme !== scheme) {
        throw new errors/* VersError */.f(`non-canonical VERS: scheme "${rawScheme}" must be lowercase`);
    }
    const rawBody = text.slice(slash + 1);
    const body = canonical ? rawBody : rawBody.trim();
    if (!body)
        throw new errors/* VersError */.f("non-canonical VERS: constraints must not be empty");
    return { scheme, body };
}
/** Splits `body` on `|` (trimming segment whitespace in lenient mode) and rejects invalid pipe placements. */
function splitPipes(body, canonical) {
    if (body.startsWith("|"))
        throw new errors/* VersError */.f("non-canonical VERS: leading pipe is not permitted");
    if (body.endsWith("|"))
        throw new errors/* VersError */.f("non-canonical VERS: trailing pipe is not permitted");
    const rawParts = body.split("|");
    const parts = canonical ? rawParts : rawParts.map((part) => part.trim());
    if (parts.some((part) => part === ""))
        throw new errors/* VersError */.f("non-canonical VERS: consecutive pipes are not permitted");
    return parts;
}
/** The parsed, sorted constraints of `body`; empty for `*`. */
function parseConstraints(scheme, body, value, canonical) {
    if (body === "*")
        return [];
    const parts = splitPipes(body, canonical);
    const versionSchemeFor = versionScheme(scheme);
    if (parts.includes("*"))
        throw new errors/* VersError */.f(`"*" must be the only constraint: ${value}`);
    const constraints = parts.map((part) => parseConstraint(part, canonical));
    const sorted = [...constraints].sort((left, right) => versionSchemeFor.compare(left.version, right.version));
    for (let index = 1; index < sorted.length; index++) {
        const previous = (0,required/* required */.m)(sorted[index - 1], "the previous constraint");
        const current = (0,required/* required */.m)(sorted[index], "the constraint");
        if (versionSchemeFor.compare(previous.version, current.version) === 0) {
            throw new errors/* VersError */.f(`Invalid VERS: version "${current.version}" appears more than once: ${value}`);
        }
    }
    if (canonical && sorted.some((constraint, index) => constraint !== constraints[index])) {
        throw new errors/* VersError */.f("non-canonical VERS: constraints are not sorted by version");
    }
    validateSequence(sorted, value);
    return sorted;
}
function vers_parse(value, canonical) {
    const { scheme, body } = splitVers(versText(value, canonical), value, canonical);
    return { scheme, constraints: parseConstraints(scheme, body, value, canonical), all: body === "*" };
}
/** Parses a VERS string in canonical form, as registry rules must be written. */
function parseVers(value) {
    return vers_parse(value, true);
}
/** Parses a VERS string, tolerating whitespace, `=` comparators, and unsorted constraints. */
function parseVersLenient(value) {
    return vers_parse(value, false);
}
/**
 * Throws when any constraint version is not a valid version of the range's scheme.
 * Parsing does not validate versions (the spec allows any string); registry rules must.
 */
function validateVersVersions(range) {
    const parsed = typeof range === "string" ? parseVers(range) : range;
    const scheme = versionScheme(parsed.scheme);
    for (const constraint of parsed.constraints)
        scheme.compare(constraint.version, constraint.version);
}
function encodeVersion(version) {
    return encodeURIComponent(version)
        .replace(/%3A/gi, ":")
        .replace(/[!*]/g, (character) => `%${character.charCodeAt(0).toString(16).toUpperCase()}`);
}
function formatVers(range) {
    const scheme = range.scheme.toLowerCase();
    if (!scheme)
        throw new VersError("VERS scheme is required.");
    if (!SCHEME_PATTERN.test(scheme))
        throw new VersError(`Invalid VERS scheme "${range.scheme}".`);
    if (range.all) {
        if (range.constraints.length > 0)
            throw new VersError('"*" must be the only constraint');
        return `vers:${scheme}/*`;
    }
    if (range.constraints.length === 0)
        throw new VersError("non-canonical VERS: constraints must not be empty");
    const parts = range.constraints.map(({ comparator, version }) => `${comparator === "=" ? "" : comparator}${encodeVersion(version)}`);
    return `vers:${scheme}/${parts.join("|")}`;
}
/** Returns the canonical form of a VERS string. */
function normalizeVers(value) {
    return formatVers(parseVersLenient(value));
}
/** Comparators whose own version is inside the range. */
const INCLUSIVE_COMPARATORS = new Set(["=", "<=", ">="]);
/** The containment procedure's first step: a version equal to an inclusive constraint is inside. */
function matchesInclusiveConstraint(constraints, compareTo) {
    return constraints.some((constraint) => INCLUSIVE_COMPARATORS.has(constraint.comparator) && compareTo(constraint) === 0);
}
/** A single bound contains versions on its open side only. */
function singleBoundContains(bound, compareTo) {
    const order = compareTo(bound);
    return isUpper(bound.comparator) ? order < 0 : order > 0;
}
/** Whether `version` lies outside a pair of bounds or in the open gap between them. */
function boundPairContains(bounds, index, compareTo) {
    const current = (0,required/* required */.m)(bounds[index], "the bound");
    const next = (0,required/* required */.m)(bounds[index + 1], "the following bound");
    if (index === 0 && isUpper(current.comparator) && compareTo(current) < 0)
        return true;
    if (index === bounds.length - 2 && isLower(next.comparator) && compareTo(next) > 0)
        return true;
    return isLower(current.comparator) && isUpper(next.comparator) && compareTo(current) > 0 && compareTo(next) < 0;
}
/** Whether any adjacent pair of bounds contains the version. */
function anyBoundPairContains(bounds, compareTo) {
    for (let index = 0; index < bounds.length - 1; index++) {
        if (boundPairContains(bounds, index, compareTo))
            return true;
    }
    return false;
}
/**
 * Checks whether a version is inside a VERS range, following the spec's containment procedure.
 * @deprecated Import from `@velella/ebb` instead; subpath imports will be removed in 1.0.
 */
function versContains(range, version) {
    const parsed = typeof range === "string" ? parseVersLenient(range) : range;
    if (parsed.all)
        return true;
    if (parsed.constraints.length === 0)
        throw new errors/* VersError */.f("non-canonical VERS: constraints must not be empty");
    const scheme = versionScheme(parsed.scheme);
    const compareTo = (constraint) => scheme.compare(version, constraint.version);
    if (parsed.constraints.some((constraint) => constraint.comparator === "!=" && compareTo(constraint) === 0))
        return false;
    if (matchesInclusiveConstraint(parsed.constraints, compareTo))
        return true;
    const bounds = parsed.constraints.filter((constraint) => constraint.comparator !== "=" && constraint.comparator !== "!=");
    if (bounds.length === 0) {
        return parsed.constraints.every((constraint) => constraint.comparator === "!=");
    }
    if (bounds.length === 1)
        return singleBoundContains((0,required/* required */.m)(bounds[0], "the single bound"), compareTo);
    return anyBoundPairContains(bounds, compareTo);
}
//# sourceMappingURL=vers.js.map

/***/ }),

/***/ 28588:
/***/ ((__unused_webpack___webpack_module__, __webpack_exports__, __webpack_require__) => {

/* harmony export */ __webpack_require__.d(__webpack_exports__, {
/* harmony export */   aD: () => (/* binding */ getCompiledVers),
/* harmony export */   zo: () => (/* binding */ compileRulesVers)
/* harmony export */ });
/* unused harmony exports COMPILED_VERS_RANGE, compileRuleVers */
/* harmony import */ var _vers_js__WEBPACK_IMPORTED_MODULE_0__ = __webpack_require__(8133);
/* @ts-self-types="./compile.d.ts" */
/**
 * Precompiles and caches VERS ranges on rule objects in memory.
 */

const COMPILED_VERS_RANGE = Symbol.for("ebb.compiledVersRange");
/**
 * Returns the cached compiled VersRange for a rule, parsing it on first access if not yet compiled.
 */
function getCompiledVers(rule) {
    const cached = rule[COMPILED_VERS_RANGE];
    if (cached !== undefined)
        return cached;
    const parsed = (0,_vers_js__WEBPACK_IMPORTED_MODULE_0__/* .parseVersLenient */ .B)(rule.vers);
    rule[COMPILED_VERS_RANGE] = parsed;
    return parsed;
}
/**
 * Precompiles the rule's vers range and caches it on the rule object in memory.
 */
function compileRuleVers(rule) {
    return getCompiledVers(rule);
}
/**
 * Precompiles vers ranges for an array of rules in place.
 */
function compileRulesVers(rules) {
    for (const rule of rules) {
        compileRuleVers(rule);
    }
}
//# sourceMappingURL=compile.js.map

/***/ }),

/***/ 63938:
/***/ ((__unused_webpack___webpack_module__, __webpack_exports__, __webpack_require__) => {

/* harmony export */ __webpack_require__.d(__webpack_exports__, {
/* harmony export */   f: () => (/* binding */ VersError)
/* harmony export */ });
/* harmony import */ var _errors_js__WEBPACK_IMPORTED_MODULE_0__ = __webpack_require__(4655);
/* @ts-self-types="./errors.d.ts" */

/** Error thrown when a VERS range, scheme, or constraint version is invalid. */
class VersError extends _errors_js__WEBPACK_IMPORTED_MODULE_0__/* .EbbError */ .e3 {
    constructor(message) {
        super("invalid-version", message);
        this.name = "VersError";
    }
}
//# sourceMappingURL=errors.js.map

/***/ }),

/***/ 66953:
/***/ ((__unused_webpack___webpack_module__, __webpack_exports__, __webpack_require__) => {

/* harmony export */ __webpack_require__.d(__webpack_exports__, {
/* harmony export */   IQ: () => (/* binding */ semverScheme),
/* harmony export */   t: () => (/* binding */ compareStrictSemver)
/* harmony export */ });
/* unused harmony export isValidStrictSemver */
/* harmony import */ var _errors_js__WEBPACK_IMPORTED_MODULE_0__ = __webpack_require__(63938);
/* @ts-self-types="./semver.d.ts" */

const MAX_LENGTH = 256;
function parseCoreNumber(raw, strict) {
    if (strict ? !/^(?:0|[1-9]\d*)$/.test(raw) : !/^\d+$/.test(raw))
        return null;
    const num = Number(raw);
    return Number.isSafeInteger(num) ? num : null;
}
function parsePrerelease(raw, strict, hadHyphen) {
    if (!raw)
        return null;
    const parts = raw.split(".");
    if (!strict && !hadHyphen) {
        // Without a hyphen (e.g. "1.2.3alpha1"), the first segment cannot start with digits or ".".
        const first = parts[0] ?? "";
        const firstPattern = raw.startsWith("-") ? /^[A-Za-z-][0-9A-Za-z-]*$/ : /^[A-Za-z][0-9A-Za-z-]*$/;
        if (!firstPattern.test(first))
            return null;
    }
    const out = [];
    for (const part of parts) {
        if (!/^[0-9A-Za-z-]+$/.test(part))
            return null;
        if (/^\d+$/.test(part)) {
            if (strict && part.length > 1 && part.startsWith("0"))
                return null;
            out.push(BigInt(part));
        }
        else {
            out.push(part);
        }
    }
    return out;
}
function parseSemverParts(value, strict) {
    if (value.length > MAX_LENGTH)
        return null;
    let rest = value.trim();
    if (strict) {
        if (rest.startsWith("v"))
            rest = rest.slice(1);
    }
    else {
        rest = rest.replace(/^[v=\s]+/, "");
    }
    const plus = rest.indexOf("+");
    if (plus !== -1) {
        const build = rest.slice(plus + 1);
        if (!build || !build.split(".").every((part) => /^[0-9A-Za-z-]+$/.test(part)))
            return null;
        rest = rest.slice(0, plus);
    }
    const match = /^(\d+)\.(\d+)\.(\d+)(.*)$/.exec(rest);
    if (!match)
        return null;
    const major = parseCoreNumber(match[1] ?? "", strict);
    const minor = parseCoreNumber(match[2] ?? "", strict);
    const patch = parseCoreNumber(match[3] ?? "", strict);
    if (major === null || minor === null || patch === null)
        return null;
    const tail = match[4] ?? "";
    if (tail === "")
        return { major, minor, patch, prerelease: [] };
    let prerelease;
    if (strict) {
        if (!tail.startsWith("-"))
            return null;
        prerelease = parsePrerelease(tail.slice(1), true, true);
    }
    else if (tail.startsWith("-") && tail.length > 1 && tail[1] !== ".") {
        prerelease = parsePrerelease(tail.slice(1), false, true);
    }
    else {
        prerelease = parsePrerelease(tail, false, false);
    }
    if (!prerelease)
        return null;
    return { major, minor, patch, prerelease };
}
function compareIdentifiers(left, right) {
    if (left === right)
        return 0;
    const leftNum = typeof left === "bigint";
    const rightNum = typeof right === "bigint";
    if (leftNum && rightNum)
        return left < right ? -1 : 1;
    if (leftNum)
        return -1;
    if (rightNum)
        return 1;
    return left < right ? -1 : 1;
}
function compareParsed(left, right) {
    if (left.major !== right.major)
        return left.major < right.major ? -1 : 1;
    if (left.minor !== right.minor)
        return left.minor < right.minor ? -1 : 1;
    if (left.patch !== right.patch)
        return left.patch < right.patch ? -1 : 1;
    const aPre = left.prerelease;
    const bPre = right.prerelease;
    if (aPre.length === 0 && bPre.length === 0)
        return 0;
    if (aPre.length === 0)
        return 1;
    if (bPre.length === 0)
        return -1;
    const limit = Math.max(aPre.length, bPre.length);
    for (let index = 0; index < limit; index++) {
        const a = aPre[index];
        const b = bPre[index];
        if (a === undefined)
            return -1;
        if (b === undefined)
            return 1;
        const order = compareIdentifiers(a, b);
        if (order !== 0)
            return order;
    }
    return 0;
}
function parseForScheme(value) {
    const parsed = parseSemverParts(value, false);
    if (parsed)
        return parsed;
    // Composer and Go-style short versions: 1, 1.2, v1.2 (optionally with a pre-release).
    const short = /^v?(\d+)(?:\.(\d+))?(-[0-9A-Za-z.-]+)?$/.exec(value);
    const padded = short ? parseSemverParts(`${short[1]}.${short[2] ?? "0"}.0${short[3] ?? ""}`, false) : null;
    if (padded)
        return padded;
    throw new _errors_js__WEBPACK_IMPORTED_MODULE_0__/* .VersError */ .f(`Invalid semver version "${value}".`);
}
function parseStrict(value) {
    const parsed = parseSemverParts(value, true);
    if (!parsed)
        throw new _errors_js__WEBPACK_IMPORTED_MODULE_0__/* .VersError */ .f(`Invalid semver version "${value}".`);
    return parsed;
}
/** @internal Validates strict SemVer 2.0.0 syntax (without importing `semver`). */
function isValidStrictSemver(value) {
    return parseSemverParts(value, true) !== null;
}
/** @internal Compares two strict SemVer 2.0.0 versions; build metadata does not affect precedence. */
function compareStrictSemver(left, right) {
    return compareParsed(parseStrict(left), parseStrict(right));
}
/**
 * Semantic Versioning 2.0 ordering for npm, cargo, golang, composer, and generic semver ranges. Build metadata is ignored.
 * @deprecated Import from `@velella/ebb` instead; subpath imports will be removed in 1.0.
 */
const semverScheme = {
    names: ["semver", "npm", "cargo", "golang", "composer"],
    compare(left, right) {
        return compareParsed(parseForScheme(left), parseForScheme(right));
    },
};
//# sourceMappingURL=semver.js.map

/***/ })

};
