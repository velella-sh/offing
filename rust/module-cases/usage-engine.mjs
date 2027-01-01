import { mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";

function clean(value) {
  if (value === undefined) return undefined;
  if (Array.isArray(value)) return value.map((item) => (item === undefined ? null : clean(item)));
  if (value && typeof value === "object") {
    return Object.fromEntries(
      Object.entries(value)
        .filter(([, item]) => item !== undefined)
        .map(([key, item]) => [key, clean(item)]),
    );
  }
  return value;
}

async function writeFiles(root, files = {}) {
  for (const [path, contents] of Object.entries(files)) {
    const target = join(root, path);
    await mkdir(dirname(target), { recursive: true });
    await writeFile(target, contents);
  }
}

async function withRoot(files, run) {
  const root = await mkdtemp(join(tmpdir(), "offing-usage-engine-"));
  try {
    await writeFiles(root, files);
    return await run(root);
  } finally {
    await rm(root, { recursive: true, force: true });
  }
}

function normalize(value, root) {
  if (typeof value === "string") {
    return value.split(root).join("<root>").replaceAll("\\", "/");
  }
  if (Array.isArray(value)) return value.map((item) => normalize(item, root));
  if (value && typeof value === "object") {
    return Object.fromEntries(
      Object.entries(value).map(([key, item]) => [key, normalize(item, root)]),
    );
  }
  return value;
}

function detectorError(spec) {
  const error = new Error(spec.message);
  error.name = spec.name ?? "Error";
  if (spec.code !== undefined) error.code = spec.code;
  return error;
}

function makeDetector(spec) {
  const detector = {
    apiVersion: spec.apiVersion ?? "offing.detector.v1",
    id: spec.id,
    async scan() {
      if (spec.error) throw detectorError(spec.error);
      return structuredClone(spec.mode === "analyze" ? [] : (spec.findings ?? []));
    },
  };
  if (spec.version !== undefined) detector.version = spec.version;
  if (spec.inputs !== undefined) detector.inputs = structuredClone(spec.inputs);
  if (spec.mode === "analyze") {
    detector.analyze = async () => {
      if (spec.error) throw detectorError(spec.error);
      return {
        findings: structuredClone(spec.findings ?? []),
        unclassified: structuredClone(spec.unclassified ?? []),
      };
    };
  }
  return detector;
}

function projectResult(result, root) {
  return normalize(
    {
      schemaVersion: result.schemaVersion,
      root: result.root,
      scannedAt: result.scannedAt,
      findings: result.findings,
      unclassified: result.unclassified,
      diagnostics: result.diagnostics,
      ...(result.coverage ? { coverage: result.coverage } : {}),
    },
    root,
  );
}

function scanOptions(input) {
  return {
    scannedAt: input.scannedAt,
    noCache: input.noCache !== false,
    ...(input.dataVersion !== undefined ? { dataVersion: input.dataVersion } : {}),
  };
}

export async function run(input, importOriginal) {
  const load = (name) => importOriginal(`${name}.js`);
  const {"configureActiveData": configure} = await load("ebb-data");
  configure({ pinnedVersion: "bundled" });
  try {
    if (input.op === "engine.scanRepository") {
      const { scanRepository } = await load("engine/index");
      return await withRoot(input.files, async (root) => {
        const detectors = input.detectors.map(makeDetector);
        const result = await scanRepository(root, detectors, scanOptions(input));
        return clean(projectResult(result, root));
      });
    }
    if (input.op === "engine.scanProjects") {
      const { scanProjects } = await load("engine/index");
      const projects = input.projects ?? [];
      const root = await mkdtemp(join(tmpdir(), "offing-usage-engine-"));
      try {
        for (const project of projects) await writeFiles(join(root, project.name), project.files ?? {});
        const byName = new Map(projects.map((project) => [project.name, join(root, project.name)]));
        const order = input.order ?? projects.map((project) => project.name);
        const paths = order.map((name) => {
          const path = byName.get(name);
          if (!path) throw new Error(`unknown project ${name}`);
          return path;
        });
        const detectors = input.detectors.map(makeDetector);
        const result = await scanProjects(paths, detectors, scanOptions(input));
        return clean(
          normalize(
            {
              schemaVersion: result.schemaVersion,
              projects: result.projects.map((project) => ({
                path: project.path,
                findings: project.findings,
                result: projectResult(project.result, root),
              })),
              total: result.total,
            },
            root,
          ),
        );
      } finally {
        await rm(root, { recursive: true, force: true });
      }
    }
    throw new Error(`unknown engine fixture op: ${input.op}`);
  } finally {
    configure();
  }
}
