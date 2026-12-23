import assert from "node:assert/strict";
import { chmod, mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { after, test } from "node:test";

import { dotnetCollector } from "../src/drift/dotnet.js";
import { goDriftCollector } from "../src/drift/go.js";
import type { DriftCollector, RuntimePin } from "../src/drift/index.js";
import { pythonCollector } from "../src/drift/python.js";
import { rustDriftCollector } from "../src/drift/rust.js";

// Edge shapes the fixture repositories do not carry: dynamic and untagged images, Azure stages,
// floors with no usable lower bound, bare .tool-versions entries, and unreadable files.

const roots: string[] = [];
after(async () => {
  await Promise.all(roots.map((root) => rm(root, { recursive: true, force: true })));
});

async function repository(files: Record<string, string>): Promise<string> {
  const root = await mkdtemp(join(tmpdir(), "offing-drift-edges-"));
  roots.push(root);
  for (const [path, contents] of Object.entries(files)) {
    await mkdir(dirname(join(root, path)), { recursive: true });
    await writeFile(join(root, path), contents);
  }
  return root;
}

type Summary = Pick<RuntimePin, "path" | "line" | "source" | "raw" | "kind"> & {
  release?: string;
  unresolved?: string;
};

async function collect(collector: DriftCollector, files: Record<string, string>): Promise<Summary[]> {
  const pins = await collector.collect(await repository(files));
  return pins
    .map(({ path, line, source, raw, kind, release, unresolved }) => ({
      path,
      line,
      source,
      raw,
      kind,
      ...(release === undefined ? {} : { release }),
      ...(unresolved === undefined ? {} : { unresolved }),
    }))
    .sort((left, right) => `${left.path}:${left.line}`.localeCompare(`${right.path}:${right.line}`));
}

const dynamic = "the image reference is dynamic.";
const azureStages = (image: string, other: string) =>
  `stages:\n  - stage: s\n    jobs:\n      - job: j\n        container: ${image}\n      - job: k\n        container: ${other}\n`;
const circleci = (image: string, orb: string) =>
  `version: 2.1\norbs:\n  o: ${orb}\njobs:\n  t:\n    parameters:\n      v:\n        type: string\n    docker:\n      - image: ${image}\n    steps: [checkout]\n`;

test("python: dynamic and untagged images, Azure stages, and floors without a usable lower bound", async () => {
  const pins = await collect(pythonCollector, {
    Dockerfile: "ARG PY=3.12\nFROM python:${PY}-slim\nFROM python\nFROM node:20\n",
    ".gitlab-ci.yml":
      "test:\n  image: python:$PY_VERSION\n  script: [pytest]\nlint:\n  image: node:$NODE\n  script: [x]\n",
    ".circleci/config.yml": circleci("cimg/python:<< parameters.v >>", "circleci/python@2"),
    "environment.yml": "dependencies:\n  - python>=3.10\n  - python<3.13\n",
    "azure-pipelines.yml": azureStages("python:$(PY)", "python:3.11"),
    "pyproject.toml": '[project]\nrequires-python = ">=3"\n',
    "setup.cfg": "[options]\npython_requires = !=3.9\n",
    ".github/workflows/ci.yml":
      "jobs:\n  t:\n    runs-on: x\n    steps:\n      - uses: actions/setup-python@v5\n        with:\n          python-version: true\n",
  });
  assert.deepEqual(pins, [
    {
      path: ".circleci/config.yml",
      line: 10,
      source: "CircleCI image",
      raw: "cimg/python:<< parameters.v >>",
      kind: "pin",
      unresolved: dynamic,
    },
    {
      path: ".gitlab-ci.yml",
      line: 2,
      source: "GitLab CI image",
      raw: "python:$PY_VERSION",
      kind: "pin",
      unresolved: dynamic,
    },
    {
      path: "azure-pipelines.yml",
      line: 5,
      source: "Azure Pipelines image",
      raw: "python:$(PY)",
      kind: "pin",
      unresolved: dynamic,
    },
    {
      path: "azure-pipelines.yml",
      line: 7,
      source: "Azure Pipelines image",
      raw: "python:3.11",
      kind: "pin",
      release: "3.11",
    },
    { path: "Dockerfile", line: 1, source: "Dockerfile ARG", raw: "3.12", kind: "pin", release: "3.12" },
    {
      path: "Dockerfile",
      line: 2,
      source: "Dockerfile FROM",
      raw: "python:${PY}-slim",
      kind: "pin",
      unresolved: dynamic,
    },
    {
      path: "Dockerfile",
      line: 3,
      source: "Dockerfile FROM",
      raw: "python",
      kind: "pin",
      unresolved: "the image names no tag.",
    },
    {
      path: "environment.yml",
      line: 2,
      source: "conda environment.yml",
      raw: "python>=3.10",
      kind: "floor",
      release: "3.10",
    },
    {
      path: "environment.yml",
      line: 3,
      source: "conda environment.yml",
      raw: "python<3.13",
      kind: "pin",
      unresolved: "the constraint names no lower bound.",
    },
    {
      path: "pyproject.toml",
      line: 2,
      source: "pyproject.toml requires-python",
      raw: ">=3",
      kind: "floor",
      unresolved: '">=3" names no minimum minor version, so the release line is unknown.',
    },
    {
      path: "setup.cfg",
      line: 2,
      source: "setup.cfg python_requires",
      raw: "!=3.9",
      kind: "floor",
      unresolved: '"!=3.9" names no minimum version.',
    },
  ]);
});

test("dotnet: dynamic images, Azure stages, netcoreapp monikers, and values without a release line", async () => {
  const pins = await collect(dotnetCollector, {
    Dockerfile: "ARG V=8.0\nFROM mcr.microsoft.com/dotnet/sdk:${V}\nFROM mcr.microsoft.com/dotnet/aspnet:8.0\n",
    ".gitlab-ci.yml": "build:\n  image: mcr.microsoft.com/dotnet/sdk:$DOTNET\n  script: [dotnet build]\n",
    ".circleci/config.yml": circleci("mcr.microsoft.com/dotnet/sdk:<< parameters.v >>", "circleci/windows@5"),
    "azure-pipelines.yml": azureStages("mcr.microsoft.com/dotnet/sdk:$(V)", "mcr.microsoft.com/dotnet/sdk:6.0"),
    "Old/Old.csproj":
      "<Project><PropertyGroup><TargetFramework>netcoreapp3.1</TargetFramework></PropertyGroup></Project>\n",
    "Five/Five.csproj":
      "<Project><PropertyGroup><TargetFramework>netcoreapp5.0</TargetFramework></PropertyGroup></Project>\n",
    "Uap/Uap.csproj": "<Project><PropertyGroup><TargetFramework>uap10.0</TargetFramework></PropertyGroup></Project>\n",
    "global.json": '{\n  "sdk": {\n    "version": "8"\n  }\n}\n',
  });
  const byRaw = new Map(pins.map((pin) => [pin.raw, pin]));
  for (const raw of [
    "mcr.microsoft.com/dotnet/sdk:${V}",
    "mcr.microsoft.com/dotnet/sdk:$DOTNET",
    "mcr.microsoft.com/dotnet/sdk:<< parameters.v >>",
    "mcr.microsoft.com/dotnet/sdk:$(V)",
  ]) {
    assert.equal(byRaw.get(raw)?.unresolved, dynamic, raw);
  }
  assert.deepEqual(
    pins.filter((pin) => pin.source === "Azure Pipelines container").map(({ line, release }) => [line, release]),
    [
      [5, undefined],
      [7, "6.0"],
    ],
  );
  assert.equal(byRaw.get("mcr.microsoft.com/dotnet/aspnet:8.0")?.release, "8.0");
  // .NET Core 3.1 and earlier keep their moniker as the release; netcoreapp5.0 is the same line as net5.0.
  assert.equal(byRaw.get("netcoreapp3.1")?.release, "netcoreapp3.1");
  assert.equal(byRaw.get("netcoreapp5.0")?.release, "5.0");
  assert.equal(byRaw.get("uap10.0")?.unresolved, '"uap10.0" is not a .NET release moniker Offing reads.');
  assert.equal(byRaw.get("8")?.unresolved, "the value names no minor version, so the release line is unknown.");
  assert.equal(pins.length, 10);
});

test("dotnet align rewrites netcoreapp and netstandard monikers and leaves unchanged ones alone", () => {
  const pin = (raw: string): RuntimePin =>
    ({ path: "App/App.csproj", line: 3, source: "TargetFramework", raw, kind: "pin", release: raw }) as RuntimePin;
  const line = (moniker: string) => `    <TargetFramework>${moniker}</TargetFramework>`;
  assert.equal(dotnetCollector.align?.(pin("netcoreapp3.1"), line("netcoreapp3.1"), "8.0"), line("net8.0"));
  assert.equal(
    dotnetCollector.align?.(pin("netstandard2.0"), line("netstandard2.0"), "netcoreapp3.1"),
    line("netcoreapp3.1"),
  );
  assert.equal(dotnetCollector.align?.(pin("netcoreapp3.1"), line("netcoreapp3.1"), "netcoreapp3.1"), undefined);
  assert.equal(dotnetCollector.align?.(pin("net48"), line("net48"), "8.0"), undefined);
});

test("go: an untagged image, Azure stages, a numeric setup-go input, and empty version files", async () => {
  const pins = await collect(goDriftCollector, {
    Dockerfile: "FROM golang\n",
    ".go-version": "# nothing pinned\n\n",
    ".tool-versions": "golang\n",
    "azure-pipelines.yml": azureStages("golang:1.21", "node:20"),
    ".github/workflows/ci.yml":
      "jobs:\n  t:\n    runs-on: x\n    steps:\n      - uses: actions/setup-go@v5\n        with:\n          go-version: 1.22\n",
  });
  assert.deepEqual(pins, [
    {
      path: ".github/workflows/ci.yml",
      line: 7,
      source: "actions/setup-go go-version",
      raw: "1.22",
      kind: "pin",
      release: "1.22",
    },
    {
      path: ".tool-versions",
      line: 1,
      source: ".tool-versions",
      raw: "golang",
      kind: "pin",
      unresolved: "the golang entry has no version",
    },
    {
      path: "azure-pipelines.yml",
      line: 5,
      source: "Azure Pipelines container",
      raw: "1.21",
      kind: "pin",
      release: "1.21",
    },
    {
      path: "Dockerfile",
      line: 1,
      source: "Dockerfile FROM",
      raw: "golang",
      kind: "pin",
      unresolved: "the image has no tag, so it follows the latest release",
    },
  ]);
});

test("rust: an untagged image, Azure stages, and .tool-versions entries without a release", async () => {
  const pins = await collect(rustDriftCollector, {
    Dockerfile: "FROM rust\n",
    ".tool-versions": "rust\n",
    "nested/.tool-versions": "nodejs 20.0.0\nrust ref:abc123\n",
    "azure-pipelines.yml": azureStages("rust:1.75", "node:20"),
  });
  assert.deepEqual(pins, [
    {
      path: ".tool-versions",
      line: 1,
      source: ".tool-versions",
      raw: "rust",
      kind: "pin",
      unresolved: "the rust entry has no version",
    },
    {
      path: "azure-pipelines.yml",
      line: 5,
      source: "Azure Pipelines container",
      raw: "1.75",
      kind: "pin",
      release: "1.75",
    },
    {
      path: "Dockerfile",
      line: 1,
      source: "Dockerfile FROM",
      raw: "rust",
      kind: "pin",
      unresolved: "the image has no tag, so it follows the latest release",
    },
    {
      path: "nested/.tool-versions",
      line: 2,
      source: ".tool-versions",
      raw: "ref:abc123",
      kind: "pin",
      unresolved: '"ref:abc123" names a source, not a release',
    },
  ]);
});

const unreadable = { skip: process.platform === "win32" ? "POSIX permissions only" : false };

test("collectors skip a directory or file they cannot read and keep the rest", unreadable, async () => {
  const cases: [DriftCollector, Record<string, string>, string, string][] = [
    [
      pythonCollector,
      { ".python-version": "3.12\n", "locked/.python-version": "3.9\n" },
      "Dockerfile",
      "FROM python:3.8\n",
    ],
    [
      dotnetCollector,
      { "global.json": '{ "sdk": { "version": "8.0.100" } }\n' },
      "Dockerfile",
      "FROM mcr.microsoft.com/dotnet/sdk:6.0\n",
    ],
    [goDriftCollector, { ".go-version": "1.22\n" }, "Dockerfile", "FROM golang:1.20\n"],
    [rustDriftCollector, { "rust-toolchain": "1.75\n" }, "Dockerfile", "FROM rust:1.70\n"],
  ];
  for (const [collector, files, blocked, contents] of cases) {
    const root = await repository({ ...files, [blocked]: contents, "locked/.keep": "" });
    await chmod(join(root, blocked), 0o000);
    await chmod(join(root, "locked"), 0o000);
    try {
      const pins = await collector.collect(root);
      const paths = new Set(pins.map((pin) => pin.path));
      // The readable top-level file is always reported, whatever the process's privileges.
      assert.ok(
        Object.keys(files).some((path) => !path.startsWith("locked/") && paths.has(path)),
        `${collector.runtime}: ${[...paths].join(", ")}`,
      );
      // Without root privileges the blocked file and directory are skipped instead of failing the walk.
      if (process.getuid?.() !== 0) {
        assert.equal(paths.has(blocked), false, collector.runtime);
        assert.equal(
          [...paths].some((path) => path.startsWith("locked/")),
          false,
          collector.runtime,
        );
      }
    } finally {
      await chmod(join(root, "locked"), 0o755);
      await chmod(join(root, blocked), 0o644);
    }
  }
});
