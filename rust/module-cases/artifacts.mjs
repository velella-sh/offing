// Trusted adapter for the v0.1.9 recording of SBOM and image ingestion, inventory,
// compatibility, drift command parsing/production claims, snippets and artifact flags.
import { execFileSync } from "node:child_process";
import { mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const REPO_ROOT = resolve(dirname(fileURLToPath(import.meta.url)), "../..");

async function fileContents(contents) {
  if (typeof contents === "string") return contents;
  if (Buffer.isBuffer(contents) || contents instanceof Uint8Array) return contents;
  if (contents && typeof contents.fixturePath === "string") {
    return readFile(resolve(REPO_ROOT, contents.fixturePath));
  }
  if (contents && Array.isArray(contents.bytes)) return Buffer.from(contents.bytes);
  throw new Error(`Unsupported file contents: ${JSON.stringify(contents)}`);
}

async function temporary(prefix) {
  return mkdtemp(join(tmpdir(), `offing-artifacts-recording-${prefix}-`));
}

async function withFiles(input, prefix, callback) {
  const root = await temporary(prefix);
  try {
    for (const [path, contents] of Object.entries(input.files ?? {})) {
      const target = join(root, path);
      await mkdir(dirname(target), { recursive: true });
      await writeFile(target, await fileContents(contents));
    }
    return await callback(root);
  } finally {
    await rm(root, { recursive: true, force: true });
  }
}

function replaceRoot(value, root) {
  if (typeof value === "string") return value.replaceAll(root, "<root>");
  if (Array.isArray(value)) return value.map((item) => replaceRoot(item, root));
  if (value && typeof value === "object") {
    return Object.fromEntries(Object.entries(value).map(([key, item]) => [key, replaceRoot(item, root)]));
  }
  return value;
}

function normalizeScanResult(result, root) {
  const normalized = replaceRoot(result, root);
  normalized.scannedAt = "2026-01-01T00:00:00.000Z";
  if (normalized.data && typeof normalized.data === "object") {
    if ("version" in normalized.data) normalized.data.version = "<data-version>";
    if ("ageDays" in normalized.data) normalized.data.ageDays = 0;
    if ("stale" in normalized.data) normalized.data.stale = false;
  }
  return normalized;
}

function replaceRootInError(error, root) {
  if (error && typeof error === "object" && typeof error.message === "string") {
    error.message = error.message.replaceAll(root, "<root>");
  }
  return error;
}

async function captureOutput(callback) {
  let stdout = "";
  let stderr = "";
  const originalOut = process.stdout.write;
  const originalErr = process.stderr.write;
  process.stdout.write = (chunk) => {
    stdout += String(chunk);
    return true;
  };
  process.stderr.write = (chunk) => {
    stderr += String(chunk);
    return true;
  };
  try {
    return { result: await callback(), stdout, stderr };
  } finally {
    process.stdout.write = originalOut;
    process.stderr.write = originalErr;
  }
}

function checkFrom(spec) {
  if (spec === undefined) return undefined;
  return (request) => {
    const versioned = request.version === undefined ? request.purl : `${request.purl}@${request.version}`;
    const entry = spec[versioned] ?? spec[request.purl];
    if (entry === undefined) {
      return {
        schemaVersion: "offing.check.v1",
        purl: request.purl,
        ...(request.version === undefined ? {} : { version: request.version }),
        status: "no-data",
        findings: [],
        message: `No lifecycle rule matches ${versioned}.`,
      };
    }
    if (entry.error) {
      const error = new Error(entry.error.message);
      error.name = entry.error.name ?? "CheckDependencyError";
      error.code = entry.error.code ?? "invalid-purl";
      throw error;
    }
    return entry;
  };
}

async function scanSbom(input, importOriginal) {
  const api = await importOriginal("sbom/input.js");
  const missing = [];
  const options = {
    onMissingPurl: (name, pointer) => missing.push({ name, pointer }),
  };
  const check = checkFrom(input.check);
  if (check) options.check = check;
  let results;
  if (input.api === "cyclonedx") results = await api.scanCycloneDx(input.document, options);
  else if (input.api === "spdx") results = await api.scanSpdx(input.document, options);
  else results = await api.scanSbomInput(input.document, options);
  // Data provenance (version and age) follows the build and the clock, not the module contract.
  return { results: results.map(({ data: _data, ...rest }) => rest), missing };
}

const IMPORTERS = {
  "k8s-workloads": ["inventory/k8s-workloads.js", "k8sWorkloadsImporter"],
  "k8s-cluster": ["inventory/k8s-cluster.js", "k8sClusterImporter"],
  "os-release": ["inventory/os-release.js", "osReleaseImporter"],
  docker: ["inventory/docker.js", "dockerInventoryImporter"],
  "aws-rds": ["inventory/aws-rds.js", "awsRdsImporter"],
  "aws-lambda": ["inventory/aws-lambda.js", "awsLambdaImporter"],
  gcp: ["inventory/gcp.js", "gcpImporter"],
  azure: ["inventory/azure.js", "azureImporter"],
  "terraform-state": ["inventory/terraform-state.js", "terraformStateImporter"],
  "aws-eks": ["inventory/aws-eks.js", "eksImporter"],
};

export async function run(input, importOriginal) {
  switch (input.op) {
    case "sbom.scan":
      return scanSbom(input, importOriginal);
    case "sbom.file":
      return withFiles(input, "sbom-file", async (root) => {
        const { scanSbomFile } = await importOriginal("sbom-scan.js");
        try {
          const result = await scanSbomFile(input.file, root, false);
          return normalizeScanResult(result, root);
        } catch (error) {
          throw replaceRootInError(error, root);
        }
      });
    case "sbom.scanFile":
      return withFiles(input, "sbom-scan-file", async (root) => {
        const { scanCycloneDxFile, scanSpdxFile } = await importOriginal("sbom/input.js");
        const path = join(root, input.file);
        try {
          const results =
            input.format === "cyclonedx" ? await scanCycloneDxFile(path) : await scanSpdxFile(path);
          return replaceRoot(
            results.map(({ data: _data, ...rest }) => rest),
            root,
          );
        } catch (error) {
          throw replaceRootInError(error, root);
        }
      });
    case "image.read": {
      return withFiles({ files: { "fixture.tar.gz": await readFile(input.archivePath) } }, "read", async (root) => {
        const { readImage } = await importOriginal("image-scan/input.js");
        const image = await readImage({ target: "fixture.tar.gz", pull: false }, root, false);
        return { config: image.config, files: Object.fromEntries(image.files) };
      });
    }
    case "image.scan":
      return withFiles({ files: { "fixture.tar.gz": await readFile(input.archivePath) } }, "scan", async (root) => {
        const { scanImage } = await importOriginal("image-scan/index.js");
        const result = await scanImage({ target: "fixture.tar.gz", pull: false }, root, false);
        return {
          schemaVersion: result.schemaVersion,
          image: result.image ?? null,
          findings: result.findings,
          diagnostics: result.diagnostics,
          coverage: result.coverage ?? null,
        };
      });
    case "image.inventory": {
      const { inventory } = await importOriginal("image-scan/inventory.js");
      return inventory(input.config, new Map(Object.entries(input.files ?? {})));
    }
    case "image.evidenceFile": {
      const { evidenceFile } = await importOriginal("image-scan/inventory.js");
      return input.paths.map((path) => evidenceFile(path));
    }
    case "inventory.parseExport": {
      const { parseExport } = await importOriginal("inventory/index.js");
      return parseExport(input.text);
    }
    case "inventory.importer": {
      const [file, name] = IMPORTERS[input.importer];
      const mod = await importOriginal(file);
      const importer = mod[name];
      return {
        id: importer.id,
        registries: [...importer.registries],
        detected: importer.detect(input.document, input.file),
        items: importer.detect(input.document, input.file) ? importer.items(input.document, input.file) : [],
      };
    }
    case "inventory.run": {
      const { runInventory } = await importOriginal("inventory/index.js");
      return withFiles(input, "inventory", async (root) => {
        const names = Object.keys(input.files ?? {});
        const report = await runInventory(
          names.map((name) => join(root, name)),
          undefined,
          input.only,
        );
        const base = (path) => path.slice(path.lastIndexOf("/") + 1);
        return {
          schemaVersion: report.schemaVersion,
          results: report.results.map((result) => ({
            ...result,
            item: { ...result.item, file: base(result.item.file) },
          })),
          unrecognized: report.unrecognized.map(base),
        };
      });
    }
    case "inventory.redact": {
      const { redactResource } = await importOriginal("inventory/command.js");
      return redactResource(input.resource);
    }
    case "inventory.renderText": {
      const { renderInventoryText } = await importOriginal("inventory/command.js");
      return renderInventoryText(input.report, { color: input.color ?? false });
    }
    case "compat.evaluateFacts": {
      const { evaluateFacts } = await importOriginal("compat-check/evaluate.js");
      return evaluateFacts(input.facts);
    }
    case "compat.versionsOf": {
      const { versionsOf } = await importOriginal("compat-check/facts.js");
      return versionsOf(input.fact);
    }
    case "compat.nearest": {
      const { nearest } = await importOriginal("compat-check/facts.js");
      return nearest(input.subject, input.candidates);
    }
    case "compat.gpu":
      return withFiles(input, "gpu", async (root) => {
        const facts = await importOriginal("compat-check/facts.js");
        const { evaluateGpu } = await importOriginal("infra-compat/gpu.js");
        const repository = await facts.openRepository(root, () => false);
        return evaluateGpu(repository, input.facts ?? []);
      });
    case "compat.kubernetes":
      return withFiles(input, "kubernetes", async (root) => {
        const facts = await importOriginal("compat-check/facts.js");
        const { evaluateKubernetes } = await importOriginal("infra-compat/kubernetes.js");
        const repository = await facts.openRepository(root, () => false);
        return evaluateKubernetes(repository);
      });
    case "drift.valueAt": {
      const { valueAt } = await importOriginal("drift/production-claims.js");
      const value = valueAt(input.document, input.pointer);
      return value === undefined ? undefined : value;
    }
    case "drift.imageTag": {
      const { imageTag } = await importOriginal("drift/production-claims.js");
      const value = imageTag(input.document, input.pointer);
      return value === undefined ? undefined : value;
    }
    case "drift.repositoryClaims":
      return withFiles(input, "claims", async (root) => {
        const { repositoryClaims } = await importOriginal("drift/production-claims.js");
        return repositoryClaims(root);
      });
    case "drift.command": {
      const { driftCommand } = await importOriginal("drift/command.js");
      const { result, stdout, stderr } = await captureOutput(() => driftCommand(input.args ?? []));
      return { code: result, stdout, stderr };
    }
    case "drift.align":
      return withFiles(input, "drift-align", async (root) => {
        const { driftCommand, collectAlignments } = await importOriginal("drift/command.js");
        const { analyzeDrift, driftCollectors } = await importOriginal("drift/index.js");
        const args = [root, "--runtime", input.runtime, "--align", input.release];
        const { result, stdout, stderr } = await captureOutput(() => driftCommand(args));
        const collectors = driftCollectors.filter((collector) => collector.runtime === input.runtime);
        const report = await analyzeDrift(root, collectors);
        const { files } = await collectAlignments(root, report, input.release);
        return {
          code: result,
          stdout,
          stderr,
          files: Object.fromEntries([...files].map(([path, file]) => [path, file.lines.join("\n")])),
        };
      });
    case "snippet.check": {
      const { checkSnippet } = await importOriginal("check-snippet.js");
      const snippet = {
        path: input.path,
        content: input.content,
        ...(input.project === undefined ? {} : { project: input.project }),
      };
      if (input.mode === "override") {
        const scan = async () => input.scan;
        return await checkSnippet(snippet, { scan });
      }
      return await checkSnippet(snippet);
    }
    case "snippet.inputProblem": {
      const { snippetInputProblem } = await importOriginal("check-snippet.js");
      const problem = snippetInputProblem(input.path, input.content);
      return problem === undefined ? undefined : problem;
    }
    case "snippet.runtime": {
      const { snippetTargetDeclarations } = await importOriginal("snippet-runtime.js");
      return snippetTargetDeclarations(input.language, input.project);
    }
    case "snippet.runtimeSummary": {
      const { snippetRuntimeSummary } = await importOriginal("snippet-runtime.js");
      const summary = snippetRuntimeSummary(input.registry, input.rule, input.path, input.declarations);
      return summary === undefined ? undefined : summary;
    }
    case "snippet.symbolFindings": {
      const { snippetSymbolFindings } = await importOriginal("snippet-symbols.js");
      return snippetSymbolFindings(input.path, input.content, input.event, input.project);
    }
    case "upgrade.validation":
      return withFiles(input, "upgrade", async (root) => {
        const { planUpgrade } = await importOriginal("upgrade/direct.js");
        const plan = await planUpgrade(root, input.name, input.version, undefined, "2026-01-01");
        return plan;
      });
    case "upgrade.plan":
      return withFiles(input, "upgrade-plan", async (root) => {
        if (input.git === true) {
          execFileSync("git", ["init", "-q"], { cwd: root });
          execFileSync("git", ["add", "-A"], { cwd: root });
        }
        const { planUpgrade } = await importOriginal("upgrade/direct.js");
        return await planUpgrade(root, input.name, input.version, undefined, "2026-01-01");
      });
    case "cli.artifactFlag": {
      const { artifactFlag } = await importOriginal("cli-artifact-scan.js");
      const value = artifactFlag(state(input));
      return value === undefined ? undefined : value;
    }
    case "cli.artifactScanProblem": {
      const { artifactScanProblem } = await importOriginal("cli-artifact-scan.js");
      const problem = artifactScanProblem(state(input), input.flag);
      return problem === undefined ? undefined : problem;
    }
    default:
      throw new Error(`unknown artifacts adapter op ${JSON.stringify(input.op)}`);
  }
}

function state(input) {
  const value = input.value;
  const values = input.values;
  return {
    args: input.args ?? [],
    command: input.command ?? "scan",
    positional: input.positional ?? [],
    optionValue(flag) {
      if (Array.isArray(values)) return values[0];
      return value;
    },
    optionValues(flag) {
      if (Array.isArray(values)) return values;
      return value === undefined ? [] : [value];
    },
  };
}
