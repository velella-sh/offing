export const id = 658;
export const ids = [658,518];
export const modules = {

/***/ 31534:
/***/ ((__webpack_module__, __webpack_exports__, __webpack_require__) => {

__webpack_require__.a(__webpack_module__, async (__webpack_handle_async_dependencies__, __webpack_async_result__) => { try {
/* harmony export */ __webpack_require__.d(__webpack_exports__, {
/* harmony export */   DS: () => (/* binding */ inspectDiscoveredConfig)
/* harmony export */ });
/* unused harmony exports inspectConfig, renderConfigDiagnostic */
/* harmony import */ var _velella_ebb_registry__WEBPACK_IMPORTED_MODULE_0__ = __webpack_require__(97770);
/* harmony import */ var node_fs_promises__WEBPACK_IMPORTED_MODULE_1__ = __webpack_require__(51455);
/* harmony import */ var node_path__WEBPACK_IMPORTED_MODULE_2__ = __webpack_require__(76760);
/* harmony import */ var ajv_dist_2020_js__WEBPACK_IMPORTED_MODULE_6__ = __webpack_require__(52210);
/* harmony import */ var jsonc_parser__WEBPACK_IMPORTED_MODULE_3__ = __webpack_require__(99547);
/* harmony import */ var _config_js__WEBPACK_IMPORTED_MODULE_4__ = __webpack_require__(19275);
/* harmony import */ var _package_files_js__WEBPACK_IMPORTED_MODULE_5__ = __webpack_require__(85903);
var __webpack_async_dependencies__ = __webpack_handle_async_dependencies__([_velella_ebb_registry__WEBPACK_IMPORTED_MODULE_0__, _config_js__WEBPACK_IMPORTED_MODULE_4__]);
([_velella_ebb_registry__WEBPACK_IMPORTED_MODULE_0__, _config_js__WEBPACK_IMPORTED_MODULE_4__] = __webpack_async_dependencies__.then ? (await __webpack_async_dependencies__)() : __webpack_async_dependencies__);







let schemaValidator;
async function compileSchema() {
    const path = await (0,_package_files_js__WEBPACK_IMPORTED_MODULE_5__/* .findPackageFile */ .UD)("schemas/config.v1.schema.json", import.meta.url);
    const schema = JSON.parse(await (0,node_fs_promises__WEBPACK_IMPORTED_MODULE_1__.readFile)(path, "utf8"));
    if (typeof schema !== "object" || schema === null || Array.isArray(schema)) {
        throw new Error("The packaged Offing config schema must be an object.");
    }
    return new ajv_dist_2020_js__WEBPACK_IMPORTED_MODULE_6__.Ajv2020({ allErrors: true, allowUnionTypes: true, ownProperties: true })
        .addFormat("date", _velella_ebb_registry__WEBPACK_IMPORTED_MODULE_0__/* .isIsoDate */ .s6)
        .compile(schema);
}
function pointerFor(path) {
    return path.map((part) => `/${String(part).replaceAll("~", "~0").replaceAll("/", "~1")}`).join("");
}
function diagnostic(file, issue, position = { line: 1, column: 1 }) {
    return { file, ...position, ...issue };
}
function syntaxIssue(message) {
    return {
        code: "invalid-json",
        severity: "error",
        pointer: "",
        message,
        suggestion: "Use strict JSON with double-quoted keys, commas between entries, and no trailing comma or comments.",
    };
}
function sourceLocations(text, file) {
    const values = new Map();
    const keys = new Map();
    const errors = [];
    const recordValue = (_offset, _length, line, column, path) => {
        values.set(pointerFor(path()), { line: line + 1, column: column + 1 });
    };
    (0,jsonc_parser__WEBPACK_IMPORTED_MODULE_3__.visit)(text, {
        onObjectBegin: recordValue,
        onArrayBegin: recordValue,
        onLiteralValue: (_value, ...location) => recordValue(...location),
        onObjectProperty(key, _offset, _length, line, column, path) {
            keys.set(pointerFor([...path(), key]), { line: line + 1, column: column + 1 });
        },
        onError(code, _offset, _length, line, column) {
            errors.push(diagnostic(file, syntaxIssue(`Invalid JSON (${(0,jsonc_parser__WEBPACK_IMPORTED_MODULE_3__.printParseErrorCode)(code)}).`), {
                line: line + 1,
                column: column + 1,
            }));
        },
    }, { disallowComments: true });
    return { values, keys, errors };
}
function expectedValue(error) {
    switch (error.keyword) {
        case "enum": {
            const values = error.params.allowedValues;
            const allowed = Array.isArray(values) ? values.map((value) => JSON.stringify(value)).join(", ") : "";
            return `Use one of: ${allowed}.`;
        }
        case "const":
            return `Use ${JSON.stringify(error.params.allowedValue)}.`;
        case "type":
            return `Use a value of type ${String(error.params.type).replaceAll(",", " or ")}.`;
        case "pattern":
            return "Use a string containing at least one non-whitespace character.";
        default:
            return "Use a value allowed by the Offing config schema.";
    }
}
function schemaDiagnostic(file, error, locations) {
    if (error.keyword === "additionalProperties") {
        const key = String(error.params.additionalProperty);
        const pointer = `${error.instancePath}${pointerFor([key])}`;
        return diagnostic(file, {
            pointer,
            code: "unknown-key",
            severity: "error",
            message: `Unknown key ${JSON.stringify(key)}.`,
            suggestion: "Remove the key or use a supported key such as failOn, ignore, dataVersion, or baseline.",
        }, locations.keys.get(pointer));
    }
    const pointer = error.instancePath;
    return diagnostic(file, {
        pointer,
        code: "invalid-value",
        severity: "error",
        message: `${pointer || "Configuration"} ${error.message ?? "does not match the config schema"}.`,
        suggestion: expectedValue(error),
    }, locations.values.get(pointer));
}
function deprecations(file, keys) {
    return ["ignorePaths", "ignore-paths"].flatMap((key) => {
        const pointer = pointerFor([key]);
        const position = keys.get(pointer);
        if (!position)
            return [];
        return [
            diagnostic(file, {
                pointer,
                code: "deprecated-key",
                severity: "warning",
                message: `Key "${key}" is deprecated.`,
                suggestion: 'Use "ignore" and keep the effective value if both spellings are present.',
            }, position),
        ];
    });
}
function limitDiagnostic(file, detail) {
    return diagnostic(file, {
        code: "input-limit",
        severity: "error",
        pointer: "",
        message: detail,
        suggestion: "Reduce the size or nesting of the configuration.",
    });
}
async function validateText(file, text) {
    const parsed = (0,_package_files_js__WEBPACK_IMPORTED_MODULE_5__/* .parseBoundedJson */ .Rj)(text);
    if (parsed?.skipped)
        return { diagnostics: [limitDiagnostic(file, parsed.skipped.detail)] };
    const locations = sourceLocations(text, file);
    if (!parsed) {
        return {
            diagnostics: locations.errors.length > 0 ? locations.errors : [diagnostic(file, syntaxIssue("Invalid JSON."))],
        };
    }
    const validate = await (schemaValidator ??= compileSchema());
    const valid = validate(parsed.value);
    return {
        diagnostics: [
            ...(validate.errors ?? []).map((error) => schemaDiagnostic(file, error, locations)),
            ...deprecations(file, locations.keys),
        ].sort((left, right) => left.line - right.line || left.column - right.column),
        ...(valid ? { value: parsed.value } : {}),
    };
}
function unreadable(file, detail) {
    return diagnostic(file, {
        code: "unreadable-file",
        severity: "error",
        pointer: "",
        message: detail,
        suggestion: "Pass the path to a readable Offing JSON config file.",
    });
}
async function inspectFile(file) {
    let input;
    try {
        if (!(await (0,node_fs_promises__WEBPACK_IMPORTED_MODULE_1__.stat)(file)).isFile())
            return { diagnostics: [unreadable(file, "Config path is not a regular file.")] };
        input = await (0,_package_files_js__WEBPACK_IMPORTED_MODULE_5__/* .readBoundedFile */ .Mv)(file);
    }
    catch (error) {
        return { diagnostics: [unreadable(file, error instanceof Error ? error.message : String(error))] };
    }
    if (!input)
        return { diagnostics: [unreadable(file, "Config file does not exist.")] };
    if (input.skipped)
        return { diagnostics: [limitDiagnostic(file, input.skipped.detail)] };
    return validateText(file, input.contents);
}
async function explicitConfigPath(path) {
    const absolute = resolve(path);
    const info = await stat(absolute).catch(() => undefined);
    if (!info?.isDirectory())
        return absolute;
    return (await findConfigFile(absolute)) ?? resolve(absolute, CONFIG_FILE_NAME);
}
/** Validate one explicit file/directory or discover the current project's config. */
async function inspectConfig(path) {
    const inspected = path === undefined
        ? await inspectDiscoveredConfig(".")
        : await inspectResolvedConfig(await explicitConfigPath(path));
    return inspected.report;
}
/** Use the scan discovery rules. The valid source value is for local callers, separately from the public report. */
async function inspectDiscoveredConfig(path) {
    const absolute = (0,node_path__WEBPACK_IMPORTED_MODULE_2__.resolve)(path);
    const info = await (0,node_fs_promises__WEBPACK_IMPORTED_MODULE_1__.stat)(absolute).catch(() => undefined);
    const start = info?.isFile() ? (0,node_path__WEBPACK_IMPORTED_MODULE_2__.dirname)(absolute) : absolute;
    return inspectResolvedConfig((await (0,_config_js__WEBPACK_IMPORTED_MODULE_4__/* .findConfigFile */ ["if"])(start)) ?? null);
}
async function inspectResolvedConfig(file) {
    const { diagnostics, value } = file === null ? { diagnostics: [], value: undefined } : await inspectFile(file);
    const report = {
        schemaVersion: "offing.config-validation.v1",
        file,
        valid: diagnostics.every((item) => item.severity !== "error"),
        diagnostics,
    };
    return { report, value };
}
function renderConfigDiagnostic({ file, line, column, message, severity, suggestion, }) {
    return `${file}:${line}:${column}: ${severity}: ${message} ${suggestion}`;
}
//# sourceMappingURL=config-validate.js.map
__webpack_async_result__();
} catch(e) { __webpack_async_result__(e); } });

/***/ }),

/***/ 69658:
/***/ ((__webpack_module__, __webpack_exports__, __webpack_require__) => {

__webpack_require__.a(__webpack_module__, async (__webpack_handle_async_dependencies__, __webpack_async_result__) => { try {
__webpack_require__.r(__webpack_exports__);
/* harmony export */ __webpack_require__.d(__webpack_exports__, {
/* harmony export */   prepareContainerTestRun: () => (/* binding */ prepareContainerTestRun),
/* harmony export */   runContainerTests: () => (/* binding */ runContainerTests)
/* harmony export */ });
/* harmony import */ var node_fs_promises__WEBPACK_IMPORTED_MODULE_0__ = __webpack_require__(51455);
/* harmony import */ var node_os__WEBPACK_IMPORTED_MODULE_1__ = __webpack_require__(48161);
/* harmony import */ var node_path__WEBPACK_IMPORTED_MODULE_2__ = __webpack_require__(76760);
/* harmony import */ var node_perf_hooks__WEBPACK_IMPORTED_MODULE_3__ = __webpack_require__(643);
/* harmony import */ var _autopilot_limits_config_js__WEBPACK_IMPORTED_MODULE_4__ = __webpack_require__(74954);
/* harmony import */ var _autopilot_limits_secrets_js__WEBPACK_IMPORTED_MODULE_5__ = __webpack_require__(49743);
/* harmony import */ var _autopilot_state_js__WEBPACK_IMPORTED_MODULE_6__ = __webpack_require__(5604);
/* harmony import */ var _autopilot_worktree_js__WEBPACK_IMPORTED_MODULE_7__ = __webpack_require__(42088);
/* harmony import */ var _config_validate_js__WEBPACK_IMPORTED_MODULE_8__ = __webpack_require__(31534);
/* harmony import */ var _offing_error_js__WEBPACK_IMPORTED_MODULE_9__ = __webpack_require__(91125);
/* harmony import */ var _detect_js__WEBPACK_IMPORTED_MODULE_10__ = __webpack_require__(84973);
/* harmony import */ var _docker_js__WEBPACK_IMPORTED_MODULE_11__ = __webpack_require__(12518);
/* harmony import */ var _profiles_js__WEBPACK_IMPORTED_MODULE_12__ = __webpack_require__(23524);
/* harmony import */ var _run_js__WEBPACK_IMPORTED_MODULE_13__ = __webpack_require__(70460);
var __webpack_async_dependencies__ = __webpack_handle_async_dependencies__([_autopilot_worktree_js__WEBPACK_IMPORTED_MODULE_7__, _config_validate_js__WEBPACK_IMPORTED_MODULE_8__, _offing_error_js__WEBPACK_IMPORTED_MODULE_9__]);
([_autopilot_worktree_js__WEBPACK_IMPORTED_MODULE_7__, _config_validate_js__WEBPACK_IMPORTED_MODULE_8__, _offing_error_js__WEBPACK_IMPORTED_MODULE_9__] = __webpack_async_dependencies__.then ? (await __webpack_async_dependencies__)() : __webpack_async_dependencies__);














const testProfiles = {
    npm: "npm",
    pnpm: "npm",
    yarn: "npm",
    pytest: "python",
    tox: "python",
    go: "go",
    maven: "java",
    gradle: "java",
};
function refused(message) {
    throw new _offing_error_js__WEBPACK_IMPORTED_MODULE_9__/* .OffingError */ .cv("invalid-argument", message);
}
async function checkTree(root) {
    const entries = await (0,node_fs_promises__WEBPACK_IMPORTED_MODULE_0__.readdir)(root, { recursive: true, withFileTypes: true });
    if (entries.length > 100_000 || entries.some((entry) => !entry.isFile() && !entry.isDirectory())) {
        refused("Container test checkout must contain only regular files and directories within the snapshot limit.");
    }
}
function checkedProfile(tests) {
    const candidates = new Set(tests.map(({ tool }) => testProfiles[tool]));
    const [profile] = candidates;
    if (candidates.size !== 1 || profile === undefined) {
        refused("Choose a checkout with one supported pinned test profile. See offing doctor --tests for detection.");
    }
    return profile;
}
function offlineSetup(step) {
    const { command, tool } = step;
    if (step.kind !== "install")
        return command;
    if (tool === "npm")
        return [...command, "--offline", "--cache", ".npm-cache", "--no-audit", "--no-fund"];
    if (tool === "pnpm" || (tool === "yarn" && command.includes("--frozen-lockfile")))
        return [...command, "--offline"];
    if (tool === "pytest" || tool === "tox")
        return [...command, "--find-links", ".wheelhouse"];
    return command;
}
function pinnedTest(step) {
    if (step.tool === "go")
        return _profiles_js__WEBPACK_IMPORTED_MODULE_12__/* .profiles */ .x.go.test;
    if (step.tool === "maven" && step.command[0] === "mvn")
        return _profiles_js__WEBPACK_IMPORTED_MODULE_12__/* .profiles */ .x.java.test;
    return step.command;
}
function nodeManager(steps) {
    if (steps.some(({ tool }) => tool === "pnpm"))
        return "pnpm";
    if (steps.some(({ tool, command }) => tool === "yarn" && command.includes("--immutable")))
        return "yarn";
    return undefined;
}
function corepackCommands(commands, manager) {
    return commands.map((command) => (command[0] === manager ? ["corepack", ...command] : command));
}
async function plannedCommands(tree, configured, steps, tests) {
    const manager = nodeManager(steps);
    const setup = configured.length > 0
        ? []
        : corepackCommands(steps.filter(({ kind }) => kind === "setup" || kind === "install").map(offlineSetup), manager);
    const archive = manager && (await (0,node_fs_promises__WEBPACK_IMPORTED_MODULE_0__.stat)((0,node_path__WEBPACK_IMPORTED_MODULE_2__.join)(tree, ".offing-corepack.tgz")).catch(() => undefined))?.isFile();
    if (archive)
        setup.unshift(["corepack", "install", "-g", "--cache-only", ".offing-corepack.tgz"]);
    const commands = configured.length > 0 ? configured : corepackCommands(tests.map(pinnedTest), manager);
    return { commands, setup };
}
async function executePlan(tree, profile, commands, setup, deadline, filter) {
    const configuration = await (0,node_fs_promises__WEBPACK_IMPORTED_MODULE_0__.mkdtemp)((0,node_path__WEBPACK_IMPORTED_MODULE_2__.join)((0,node_os__WEBPACK_IMPORTED_MODULE_1__.tmpdir)(), "offing-test-docker-"));
    try {
        const runner = (0,_docker_js__WEBPACK_IMPORTED_MODULE_11__.pinnedDockerRunner)(await (0,_docker_js__WEBPACK_IMPORTED_MODULE_11__.connectDocker)(configuration));
        const execute = await runner.prepare(profile, tree, { setup });
        const results = [];
        for (const command of commands) {
            const timeout = Math.min(120_000, Math.floor(deadline - node_perf_hooks__WEBPACK_IMPORTED_MODULE_3__.performance.now()));
            if (timeout < 1)
                refused("Container test run reached its wall-time budget.");
            let attempt = 1;
            results.push(await (0,_run_js__WEBPACK_IMPORTED_MODULE_13__/* .runApprovedTest */ .N)(command, (argv, output) => {
                const current = attempt;
                attempt = 2;
                return execute(argv, output, true, current);
            }, timeout, deadline, filter));
        }
        return results;
    }
    finally {
        await (0,node_fs_promises__WEBPACK_IMPORTED_MODULE_0__.rm)(configuration, { recursive: true, force: true });
    }
}
/** Freeze the approved argv and profile before edits. Each invocation tests a fresh private snapshot. */
async function prepareContainerTestRun(tree, filter) {
    await checkTree(tree);
    const { report, value } = await (0,_config_validate_js__WEBPACK_IMPORTED_MODULE_8__/* .inspectDiscoveredConfig */ .DS)(tree);
    if (!report.valid)
        refused("Fix the committed Offing configuration before running container tests.");
    const section = value && typeof value === "object" && "autopilot" in value ? value.autopilot : undefined;
    const config = (0,_autopilot_limits_config_js__WEBPACK_IMPORTED_MODULE_4__/* .parseAutopilotConfig */ .F)(section);
    const { steps } = await (0,_detect_js__WEBPACK_IMPORTED_MODULE_10__/* .detectTestPlan */ .P)(tree, "linux");
    const tests = steps.filter(({ kind }) => kind === "test");
    const profile = checkedProfile(tests);
    const { commands, setup } = await plannedCommands(tree, config.tests, steps, tests);
    if (commands.length > 64)
        refused("Limit an individual test run to 64 commands.");
    return {
        config,
        async run(deadline) {
            await checkTree(tree);
            return executePlan(tree, profile, commands, setup, deadline, filter);
        },
    };
}
async function runInCheckout(tree) {
    const plan = await prepareContainerTestRun(tree);
    const runs = await plan.run(node_perf_hooks__WEBPACK_IMPORTED_MODULE_3__.performance.now() + plan.config.budget.run.wallTimeMs);
    const { redact } = (0,_autopilot_limits_secrets_js__WEBPACK_IMPORTED_MODULE_5__/* .childEnvironments */ .J)(process.env, plan.config.driver, plan.config.secretEnv);
    const lines = runs.flatMap(({ command, attempts, flaky }) => [
        `${attempts.at(-1)?.status ?? "failed"} ${JSON.stringify(command.map(redact))}`,
        ...flaky.map(({ name }) => `  Flaky test: ${JSON.stringify(redact(name))}`),
    ]);
    return {
        output: lines.join("\n") + "\n",
        passed: runs.every(({ attempts }) => attempts.at(-1)?.status === "passed"),
    };
}
/** Run only the tests requested for an immutable local checkout inside the pinned Docker sandbox. */
async function runContainerTests(root) {
    let result;
    const location = await (0,_autopilot_worktree_js__WEBPACK_IMPORTED_MODULE_7__/* .withAutopilotWorktree */ .d_)(root, (0,_autopilot_state_js__WEBPACK_IMPORTED_MODULE_6__/* .startRun */ .AD)("prepare"), async (tree) => {
        result = await runInCheckout(tree);
    });
    await (0,_autopilot_worktree_js__WEBPACK_IMPORTED_MODULE_7__/* .undoAutopilotWorktree */ .BL)(root, location.id);
    if (!result)
        throw new Error("Container test checkout produced no result.");
    return result;
}
//# sourceMappingURL=consumer.js.map
__webpack_async_result__();
} catch(e) { __webpack_async_result__(e); } });

/***/ }),

/***/ 12518:
/***/ ((__unused_webpack___webpack_module__, __webpack_exports__, __webpack_require__) => {

__webpack_require__.r(__webpack_exports__);
/* harmony export */ __webpack_require__.d(__webpack_exports__, {
/* harmony export */   archiveTree: () => (/* binding */ archiveTree),
/* harmony export */   connectDocker: () => (/* binding */ connectDocker),
/* harmony export */   dockerArgs: () => (/* binding */ dockerArgs),
/* harmony export */   dockerExecArgs: () => (/* binding */ dockerExecArgs),
/* harmony export */   pinnedDockerRunner: () => (/* binding */ pinnedDockerRunner),
/* harmony export */   prepareImage: () => (/* binding */ prepareImage),
/* harmony export */   sandbox: () => (/* binding */ sandbox)
/* harmony export */ });
/* harmony import */ var node_child_process__WEBPACK_IMPORTED_MODULE_0__ = __webpack_require__(31421);
/* harmony import */ var node_crypto__WEBPACK_IMPORTED_MODULE_1__ = __webpack_require__(77598);
/* harmony import */ var node_fs_promises__WEBPACK_IMPORTED_MODULE_2__ = __webpack_require__(51455);
/* harmony import */ var node_os__WEBPACK_IMPORTED_MODULE_3__ = __webpack_require__(48161);
/* harmony import */ var node_path__WEBPACK_IMPORTED_MODULE_4__ = __webpack_require__(76760);
/* harmony import */ var node_util__WEBPACK_IMPORTED_MODULE_5__ = __webpack_require__(57975);
/* harmony import */ var _autopilot_limits_secrets_js__WEBPACK_IMPORTED_MODULE_6__ = __webpack_require__(49743);
/* harmony import */ var _detectors_dotnet_msbuild_xml_js__WEBPACK_IMPORTED_MODULE_7__ = __webpack_require__(8400);
/* harmony import */ var _profiles_js__WEBPACK_IMPORTED_MODULE_8__ = __webpack_require__(23524);









const execute = (0,node_util__WEBPACK_IMPORTED_MODULE_5__.promisify)(node_child_process__WEBPACK_IMPORTED_MODULE_0__.execFile);
const platform = "linux/amd64";
const captureLimit = 8 * 1024 * 1024;
const worktree = "/work/tree";
const reportLimit = 32;
async function connectDocker(config, maxBuffer = captureLimit) {
    const sockets = [(0,node_path__WEBPACK_IMPORTED_MODULE_4__.join)((0,node_os__WEBPACK_IMPORTED_MODULE_3__.homedir)(), ".docker/run/docker.sock"), "/var/run/docker.sock"];
    const { tests } = (0,_autopilot_limits_secrets_js__WEBPACK_IMPORTED_MODULE_6__/* .childEnvironments */ .J)(process.env, "replay", []);
    for (const socket of sockets) {
        if (!(await (0,node_fs_promises__WEBPACK_IMPORTED_MODULE_2__.stat)(socket).catch(() => null))?.isSocket())
            continue;
        return (args, signal) => execute("docker", ["--host", `unix://${socket}`, ...args], {
            env: { ...tests, DOCKER_CONFIG: config },
            encoding: "buffer",
            maxBuffer,
            ...(signal ? { signal } : { timeout: 180_000 }),
        });
    }
    throw new Error("A local Docker daemon is required. Start Docker and run again.");
}
async function prepareImage(docker, profile, dockerfile, image = _profiles_js__WEBPACK_IMPORTED_MODULE_8__/* .profiles */ .x[profile].image) {
    if (profile !== "kubernetes") {
        const installed = await docker(["image", "inspect", "--format", "{{.Os}}/{{.Architecture}}", image]).catch(() => null);
        if (installed?.stdout.toString().trim() !== platform)
            await docker(["pull", "--platform", platform, image]);
        return image;
    }
    const child = docker(["build", "--platform", platform, "--network", "none", "--quiet", "-"]);
    child.child.stdin?.on("error", () => { });
    child.child.stdin?.end(dockerfile);
    const id = (await child).stdout.toString().trim();
    if (!/^sha256:[a-f0-9]{64}$/u.test(id))
        throw new Error("Kubeconform image build did not return an immutable ID.");
    return id;
}
async function archiveTree(root) {
    const { stdout } = await execute("tar", ["-cf", "-", "--no-xattrs", "--exclude=.git", "-C", root, "."], {
        env: { PATH: process.env.PATH, COPYFILE_DISABLE: "1" },
        encoding: "buffer",
        maxBuffer: 100 * 1024 * 1024,
        timeout: 60_000,
    });
    return stdout;
}
/** No mounts, Docker socket, network, secrets, or host state are exposed to the case. */
function dockerArgs(name, image) {
    return [
        "run",
        "--name",
        name,
        "--rm",
        "--detach",
        "--pull=never",
        "--platform",
        platform,
        "--network",
        "none",
        "--read-only",
        "--tmpfs",
        "/work:rw,exec,nosuid,nodev,mode=1777,size=768m",
        "--tmpfs",
        "/tmp:rw,exec,nosuid,nodev,mode=1777,size=128m",
        "--user",
        "65532:65532",
        "--cap-drop",
        "ALL",
        "--security-opt",
        "no-new-privileges",
        "--pids-limit",
        "128",
        "--memory",
        "1024m",
        "--memory-swap",
        "1024m",
        "--cpus",
        "2",
        "--log-driver",
        "none",
        "--env",
        "HOME=/tmp",
        "--env",
        "GOTOOLCHAIN=local",
        "--env",
        "PIP_NO_INDEX=1",
        "--env",
        "COREPACK_ENABLE_NETWORK=0",
        "--env",
        "TF_IN_AUTOMATION=1",
        "--entrypoint",
        "/bin/sh",
        image,
        "-ec",
        "exec sleep 150",
    ];
}
function dockerExecArgs(name, command, attempt) {
    const metadata = attempt === undefined ? [] : ["--env", "OFFING_TEST_ATTEMPT=" + attempt];
    // BusyBox and GNU both accept a bare seconds value. The caller aborts and removes the sandbox first.
    return ["exec", ...metadata, "--workdir", worktree, name, "timeout", "130", ...command];
}
function commandFailure(error) {
    if (typeof error === "object" &&
        error !== null &&
        "code" in error &&
        typeof error.code === "number" &&
        error.code !== 125 &&
        "stdout" in error &&
        Buffer.isBuffer(error.stdout) &&
        "stderr" in error &&
        Buffer.isBuffer(error.stderr))
        return { exitCode: error.code, stdout: error.stdout, stderr: error.stderr };
    return null;
}
const readReports = `
count=0
for report in junit.xml .offing-junit.xml target/surefire-reports/TEST-*.xml \
  */target/surefire-reports/TEST-*.xml build/test-results/test/TEST-*.xml \
  */build/test-results/test/TEST-*.xml TestResults/junit.xml TestResults/*/junit.xml
do
  [ -f "$report" ] && [ ! -L "$report" ] || continue
  [ "$(realpath "./$report")" = "/work/tree/$report" ] || continue
  count=$((count + 1))
  [ "$count" -le "$1" ] || exit 1
  head -c "$2" -- "$report"
  printf '\\000'
done`;
async function captureReports(docker, name, signal) {
    const args = [
        "exec",
        "--workdir",
        worktree,
        name,
        "sh",
        "-ec",
        readReports,
        "sh",
        String(reportLimit),
        String(_detectors_dotnet_msbuild_xml_js__WEBPACK_IMPORTED_MODULE_7__/* .MAXIMUM_INPUT_BYTES */ .qd + 1),
    ];
    const result = await docker(args, signal).catch(() => undefined);
    if (!result)
        return undefined;
    const { stdout } = result;
    if (stdout.length === 0)
        return [];
    const raw = stdout.toString("utf8").split("\0");
    if (raw.pop() !== "" || raw.length > reportLimit)
        return undefined;
    return raw.every((report) => Buffer.byteLength(report) <= _detectors_dotnet_msbuild_xml_js__WEBPACK_IMPORTED_MODULE_7__/* .MAXIMUM_INPUT_BYTES */ .qd) ? raw : undefined;
}
async function executeCommand(docker, name, command, output, attempt) {
    const child = docker(dockerExecArgs(name, command, attempt), output.signal);
    const result = await child.then(({ stdout, stderr }) => ({ stdout, stderr, exitCode: 0 }), (error) => {
        const failure = commandFailure(error);
        if (failure)
            return failure;
        // execFile includes collected bytes when Docker is aborted. Preserve the partial log.
        if (output.signal.aborted && typeof error === "object" && error !== null) {
            if ("stdout" in error && Buffer.isBuffer(error.stdout))
                output.stdout(error.stdout);
            if ("stderr" in error && Buffer.isBuffer(error.stderr))
                output.stderr(error.stderr);
        }
        throw new Error("Docker runner failed before completing its command.", { cause: error });
    });
    output.stdout(result.stdout);
    output.stderr(result.stderr);
    return result.exitCode;
}
function sandbox(docker, image, source, setup = []) {
    return async (command, output, collectReports, attempt) => {
        const name = `offing-fix-eval-${(0,node_crypto__WEBPACK_IMPORTED_MODULE_1__.randomUUID)()}`;
        try {
            await docker(dockerArgs(name, image), output.signal);
            const unpack = docker(["exec", "-i", name, "sh", "-ec", "mkdir -p /work/tree && tar -xf - -C /work/tree"], output.signal);
            unpack.child.stdin?.on("error", () => { });
            unpack.child.stdin?.end(source);
            await unpack;
            for (const prerequisite of setup) {
                const exitCode = await executeCommand(docker, name, prerequisite, output);
                if (exitCode !== 0)
                    return { exitCode };
            }
            const previous = collectReports ? await captureReports(docker, name, output.signal) : undefined;
            const exitCode = await executeCommand(docker, name, command, output, attempt);
            if (!previous)
                return { exitCode };
            const priorReports = new Set(previous);
            const reports = await captureReports(docker, name, output.signal);
            return { exitCode, reports: reports?.filter((report) => !priorReports.has(report)) ?? [] };
        }
        finally {
            await docker(["rm", "--force", name], AbortSignal.timeout(10_000)).catch(() => { });
        }
    };
}
/** Reuse prepared images while taking a fresh snapshot for each approved checkout. */
function pinnedDockerRunner(docker, kubernetesRecipe) {
    const images = new Map();
    return {
        get images() {
            return images;
        },
        async prepare(profile, root, { image: pinnedImage, setup } = {}) {
            const key = pinnedImage === undefined ? profile : `${profile}:${pinnedImage}`;
            let image = images.get(key);
            if (image === undefined) {
                const recipe = profile === "kubernetes" ? await kubernetesRecipe?.() : undefined;
                image = await prepareImage(docker, profile, recipe ?? "", pinnedImage);
                images.set(key, image);
            }
            return sandbox(docker, image, await archiveTree(root), setup);
        },
    };
}
//# sourceMappingURL=docker.js.map

/***/ }),

/***/ 23524:
/***/ ((__unused_webpack___webpack_module__, __webpack_exports__, __webpack_require__) => {

/* harmony export */ __webpack_require__.d(__webpack_exports__, {
/* harmony export */   x: () => (/* binding */ profiles)
/* harmony export */ });
/* unused harmony export isProfile */
const profiles = {
    npm: {
        image: "docker.io/library/node@sha256:e0e989b967dacc279681ed81774b2ce9eeebbb0efb8e0c427573235bebf1eda1",
        build: ["sh", "-ec", "npm ci --offline --cache .npm-cache --no-audit --no-fund && npm run build"],
        test: ["sh", "-ec", "npm ci --offline --cache .npm-cache --no-audit --no-fund && npm test"],
    },
    python: {
        image: "docker.io/library/python@sha256:65e09d48d9005cdb8d1bde2e56462817859655bc06b8828d60bed4cfbbaf76d1",
        build: ["python", "-m", "compileall", "-q", "."],
        test: ["python", "-m", "unittest", "discover"],
    },
    go: {
        image: "docker.io/library/golang@sha256:66c04b389c4b0a2e0f0d51f3a37de0109650887a321b2a3b8cd9f573d7490a01",
        build: ["go", "build", "-mod=vendor", "./..."],
        test: ["go", "test", "-mod=vendor", "./..."],
    },
    java: {
        image: "docker.io/library/maven@sha256:80034909d9a9f0b89d3d2c583f07f3b7650309bc4e6b886ad5b860b9e1bfa439",
        build: [
            "mvn",
            "--offline",
            "--batch-mode",
            "-Dmaven.repo.local=/work/tree/.m2/repository",
            "-DskipTests",
            "package",
        ],
        test: ["mvn", "--offline", "--batch-mode", "-Dmaven.repo.local=/work/tree/.m2/repository", "test"],
    },
    terraform: {
        image: "docker.io/hashicorp/terraform@sha256:593ec1064a1ecec0290938e1231d4c1e0950536a75bd1d07159e60aff9945ea5",
        build: ["terraform", "validate", "-no-color"],
    },
    kubernetes: {
        image: "docker.io/library/node@sha256:e0e989b967dacc279681ed81774b2ce9eeebbb0efb8e0c427573235bebf1eda1",
        build: [
            "/usr/local/bin/kubeconform",
            "-strict",
            "-summary",
            "-schema-location",
            "./schemas/{{.ResourceKind}}{{.KindSuffix}}.json",
            "./manifests",
        ],
    },
    "github-actions": {
        image: "docker.io/rhysd/actionlint@sha256:9d36088643581e728c969f35141f88139fec77280b2be23c1f66f8e40e1025e7",
        build: [
            "sh",
            "-ec",
            'set -- .github/workflows/*.yml .github/workflows/*.yaml; for f do if [ -f "$f" ]; then set -- "$@" "$f"; fi; shift; done; [ "$#" -gt 0 ]; actionlint "$@"',
        ],
    },
};
function isProfile(name) {
    return Object.hasOwn(profiles, name);
}
//# sourceMappingURL=profiles.js.map

/***/ }),

/***/ 70460:
/***/ ((__unused_webpack___webpack_module__, __webpack_exports__, __webpack_require__) => {


// EXPORTS
__webpack_require__.d(__webpack_exports__, {
  N: () => (/* binding */ runApprovedTest)
});

// EXTERNAL MODULE: external "node:crypto"
var external_node_crypto_ = __webpack_require__(77598);
// EXTERNAL MODULE: external "node:perf_hooks"
var external_node_perf_hooks_ = __webpack_require__(643);
// EXTERNAL MODULE: ./dist/src/detectors/dotnet/msbuild-xml.js
var msbuild_xml = __webpack_require__(8400);
;// CONCATENATED MODULE: ./dist/src/test-runners/junit.js

function attribute(element, key) {
    return element.attributes.get(key)?.value || undefined;
}
function identify(testCase) {
    const name = attribute(testCase, "name") ?? "(unnamed test)";
    const className = attribute(testCase, "classname");
    const file = attribute(testCase, "file") ?? attribute(testCase, "filepath");
    return {
        name: (className ? `${className}::${name}` : name).slice(0, 1024),
        file: file?.replaceAll("\\", "/").slice(0, 4096) ?? null,
    };
}
/** Tests are identified by the report's case name and optional source path. */
function testKey(test) {
    return JSON.stringify([test.name, test.file]);
}
function isCase(node) {
    if (node.name !== "testcase" || !node.parent)
        return false;
    const { parent } = node;
    return parent.name === "testsuite" || (parent.name === "testsuites" && !parent.parent);
}
/** Accepts bounded JUnit XML; a missing or invalid document signals fallback to the process outcome. */
function parseJUnit(contents, candidates) {
    const document = (0,msbuild_xml/* readXml */.km)(contents);
    if (!document || (document.name !== "testsuite" && document.name !== "testsuites"))
        return undefined;
    const totals = { tests: 0, passed: 0, failed: 0, skipped: 0 };
    const failures = [];
    const repaired = new Set();
    const stillFailing = new Set();
    for (const testCase of (0,msbuild_xml/* walk */.GG)(document)) {
        if (!isCase(testCase))
            continue;
        totals.tests += 1;
        const failure = testCase.children.find((node) => node.name === "failure" || node.name === "error");
        if (failure) {
            totals.failed += 1;
            const message = attribute(failure, "message") ?? (failure.text.trim() || "Test failed.");
            const identity = identify(testCase);
            const key = testKey(identity);
            if (candidates.has(key))
                stillFailing.add(key);
            failures.push({ ...identity, message: message.slice(0, 4096) });
        }
        else if (testCase.children.some((node) => node.name === "skipped"))
            totals.skipped += 1;
        else {
            totals.passed += 1;
            if (candidates.size) {
                const key = testKey(identify(testCase));
                if (candidates.has(key))
                    repaired.add(key);
            }
        }
    }
    return { totals, failures, repaired, stillFailing };
}
//# sourceMappingURL=junit.js.map
;// CONCATENATED MODULE: ./dist/src/test-runners/run.js



const tailLimit = 4096;
const maxReports = 32;
const streamLimit = 8 * 1024 * 1024;
function captureLog() {
    const hash = (0,external_node_crypto_.createHash)("sha256");
    let tail = Buffer.alloc(0);
    return {
        write: (chunk) => {
            hash.update(chunk);
            const last = Buffer.from(chunk.subarray(-tailLimit));
            tail = Buffer.concat([tail.subarray(Math.max(0, tail.length + last.length - tailLimit)), last]);
        },
        finish() {
            return { sha256: hash.digest("hex"), tail: tail.toString("utf8") };
        },
    };
}
function filterLog(filter) {
    const log = captureLog();
    if (!filter)
        return log;
    const chunks = [];
    let bytes = 0;
    return {
        write(chunk) {
            bytes += chunk.length;
            if (bytes > streamLimit)
                throw new Error("Test stream exceeds the proof capture limit.");
            chunks.push(Buffer.from(chunk));
        },
        finish() {
            log.write(Buffer.from(filter(Buffer.concat(chunks).toString("utf8"))));
            return log.finish();
        },
    };
}
function summarizeReports(reports, candidates) {
    let totals = null;
    const failures = [];
    const repaired = new Set();
    const stillFailing = new Set();
    if (reports.length > maxReports)
        return { totals, failures, repaired };
    for (const report of reports) {
        const parsed = parseJUnit(report, candidates);
        if (!parsed)
            return { totals: null, failures: [], repaired: new Set() };
        totals ??= { tests: 0, passed: 0, failed: 0, skipped: 0 };
        totals.tests += parsed.totals.tests;
        totals.passed += parsed.totals.passed;
        totals.failed += parsed.totals.failed;
        totals.skipped += parsed.totals.skipped;
        if (failures.length < 1000)
            failures.push(...parsed.failures.slice(0, 1000 - failures.length));
        for (const key of parsed.repaired)
            repaired.add(key);
        for (const key of parsed.stillFailing)
            stillFailing.add(key);
    }
    for (const key of stillFailing)
        repaired.delete(key);
    return { totals, failures, repaired };
}
async function runAttempt(command, execute, timeoutMs, candidates, filter) {
    const signal = AbortSignal.timeout(timeoutMs);
    const stdout = filterLog(filter);
    const stderr = filterLog(filter);
    const start = external_node_perf_hooks_.performance.now();
    const execution = await execute(command, { signal, stdout: stdout.write, stderr: stderr.write }).catch((error) => {
        if (signal.aborted)
            return { exitCode: null };
        throw error;
    });
    const durationMs = Math.round(external_node_perf_hooks_.performance.now() - start);
    const timedOut = signal.aborted || durationMs > timeoutMs;
    const { totals, failures, repaired } = summarizeReports(execution.reports ?? [], candidates);
    const status = timedOut ? "timed-out" : execution.exitCode === 0 && !totals?.failed ? "passed" : "failed";
    const attempt = {
        exitCode: timedOut ? null : execution.exitCode,
        durationMs,
        status,
        totals,
        failures,
        logs: { stdout: stdout.finish(), stderr: stderr.finish() },
    };
    if (timedOut || execution.exitCode === null)
        repaired.clear();
    return { attempt, repaired };
}
/** Records an approved test command, retrying once within the caller's optional monotonic deadline. */
async function runApprovedTest(command, execute, timeoutMs, deadline = Infinity, filter) {
    if (!Number.isInteger(timeoutMs) || timeoutMs < 1 || timeoutMs > 2_147_483_647) {
        throw new RangeError("Test timeout must be an integer between 1 and 2147483647 milliseconds.");
    }
    const remaining = () => Math.max(1, Math.min(timeoutMs, Math.ceil(deadline - external_node_perf_hooks_.performance.now())));
    const { attempt: first } = await runAttempt(command, execute, remaining(), new Set(), filter);
    const result = { schemaVersion: "offing.test-run.v1", command, attempts: [first], flaky: [] };
    if (first.status !== "failed" || first.exitCode === null || external_node_perf_hooks_.performance.now() >= deadline)
        return result;
    const { attempt: retry, repaired } = await runAttempt(command, execute, remaining(), new Set(first.failures.map(testKey)), filter);
    result.attempts = [first, retry];
    result.flaky = first.failures.filter((failure) => repaired.has(testKey(failure)));
    return result;
}
//# sourceMappingURL=run.js.map

/***/ })

};
