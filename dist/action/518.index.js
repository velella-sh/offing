export const id = 518;
export const ids = [518];
export const modules = {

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

/***/ })

};
