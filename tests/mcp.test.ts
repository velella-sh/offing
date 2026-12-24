import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { once } from "node:events";
import { mkdtemp, mkdir, readFile, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { createInterface } from "node:readline";
import { after, test } from "node:test";

import { InMemoryTransport } from "@modelcontextprotocol/server";

import { createOffingMcpServer, MCP_OUTPUT_SCHEMA_FILES, MCP_TOOL_ANNOTATIONS, MCP_TOOL_NAMES } from "../src/mcp.js";

interface RpcResponse {
  id: number;
  result?: Record<string, unknown>;
  error?: { message?: string };
}

const temporaryRoots: string[] = [];

/** The exact tool list the server advertises: names, descriptions, input schemas, output schemas, and annotations. */
const TOOL_SCHEMAS = resolve("tests/fixtures/mcp-tool-schemas.json");

after(async () => {
  await Promise.all(temporaryRoots.map((root) => rm(root, { recursive: true, force: true })));
});

async function fixtureRepository(): Promise<{ root: string; workflow: string }> {
  const root = await mkdtemp(join(tmpdir(), "offing mcp-"));
  temporaryRoots.push(root);
  const workflows = join(root, ".github", "workflows");
  await mkdir(workflows, { recursive: true });
  const workflow = join(workflows, "ci.yml");
  await writeFile(workflow, "jobs:\n  test:\n    steps:\n      - uses: actions/checkout@v4\n");
  return { root, workflow };
}

async function connectTestClient() {
  const server = createOffingMcpServer();
  const [clientTransport, serverTransport] = InMemoryTransport.createLinkedPair();
  const pending = new Map<number, (response: RpcResponse) => void>();
  const notifications: string[] = [];
  let nextId = 1;

  clientTransport.onmessage = (message) => {
    const response = message as RpcResponse & { method?: string };
    if (typeof response.id === "number") pending.get(response.id)?.(response);
    else if (response.method) notifications.push(response.method);
  };
  await clientTransport.start();
  await server.connect(serverTransport);

  const request = async (method: string, params?: Record<string, unknown>) => {
    const id = nextId;
    nextId += 1;
    const response = new Promise<RpcResponse>((resolve) => pending.set(id, resolve));
    await clientTransport.send({ jsonrpc: "2.0", id, method, ...(params ? { params } : {}) } as never);
    const received = await response;
    pending.delete(id);
    if (received.error) throw new Error(received.error.message ?? "MCP request failed");
    return received.result ?? {};
  };

  await request("initialize", {
    protocolVersion: "2025-11-25",
    capabilities: {},
    clientInfo: { name: "offing-test", version: "1.0.0" },
  });
  await clientTransport.send({
    jsonrpc: "2.0",
    method: "notifications/initialized",
  } as never);

  return {
    request,
    notifications,
    async close() {
      await clientTransport.close();
      await server.close();
    },
  };
}

test("local MCP server exposes the complete scan-to-verification workflow", async () => {
  const { root, workflow } = await fixtureRepository();
  const client = await connectTestClient();

  try {
    const listed = await client.request("tools/list");
    const tools = listed.tools as Array<{ name: string; annotations?: Record<string, unknown> }>;
    assert.deepEqual(
      tools.map((tool) => tool.name),
      [...MCP_TOOL_NAMES],
    );
    assert.ok(
      tools.every((tool) =>
        Object.entries(MCP_TOOL_ANNOTATIONS).every(([key, value]) => tool.annotations?.[key] === value),
      ),
    );

    const scan = await client.request("tools/call", {
      name: "scan_repository",
      arguments: { repository_path: root },
    });
    const scanContent = scan.structuredContent as {
      schemaVersion: string;
      findings: Array<{ id: string }>;
    };
    assert.equal(scanContent.schemaVersion, "offing.scan.v1");
    assert.equal(scanContent.findings.length, 1);
    const findingId = scanContent.findings[0]!.id;

    const deprecations = await client.request("tools/call", {
      name: "list_deprecations",
      arguments: { repository_path: root },
    });
    assert.equal((deprecations.structuredContent as { schemaVersion: string }).schemaVersion, "offing.deprecations.v1");
    const deprecationsSchema = JSON.parse(await readFile(resolve("schemas/deprecations.v1.schema.json"), "utf8")) as {
      required: string[];
    };
    for (const key of deprecationsSchema.required)
      assert.ok(key in (deprecations.structuredContent as object), `missing ${key}`);

    const explanation = await client.request("tools/call", {
      name: "explain_deprecation",
      arguments: { finding_id: findingId, repository_path: root },
    });
    assert.equal((explanation.structuredContent as { id: string }).id, findingId);

    const context = await client.request("tools/call", {
      name: "create_migration_context",
      arguments: { finding_id: findingId, repository_path: root },
    });
    assert.equal((context.structuredContent as { schemaVersion: string }).schemaVersion, "offing.context.v1");

    // One ordinary finding must not push the verify result over the answer size limit.
    const unchanged = await client.request("tools/call", {
      name: "verify_migration",
      arguments: { finding_id: findingId, repository_path: root },
    });
    assert.ok((unchanged.structuredContent as { verifyResult?: unknown }).verifyResult, "verifyResult is returned");

    await writeFile(workflow, "jobs:\n  test:\n    steps:\n      - uses: actions/checkout@v7\n");
    const verification = await client.request("tools/call", {
      name: "verify_migration",
      arguments: { finding_id: findingId, repository_path: root },
    });
    const verificationContent = verification.structuredContent as {
      schemaVersion: string;
      verified: boolean;
      commandsExecuted: boolean;
      remainingFindings: unknown[];
    };
    assert.equal(verificationContent.schemaVersion, "offing.verification.v1");
    assert.equal(verificationContent.verified, true);
    assert.equal(verificationContent.commandsExecuted, false);
    assert.deepEqual(verificationContent.remainingFindings, []);
    const dependency = await client.request("tools/call", {
      name: "check_dependency",
      arguments: { purl: "pkg:npm/request@2.88.2" },
    });
    const dependencyContent = dependency.structuredContent as {
      schemaVersion: string;
      status: string;
      severity: string;
      findings: Array<{ ruleId: string; replacement?: string; sources: unknown[] }>;
    };
    assert.equal(dependencyContent.schemaVersion, "offing.check.v1");
    assert.equal(dependencyContent.status, "affected");
    assert.equal(dependencyContent.findings[0]!.ruleId, "npm.package.request.deprecated");
    assert.ok(dependencyContent.findings[0]!.replacement);
    const checkSchema = JSON.parse(await readFile(resolve("schemas/check.v1.schema.json"), "utf8")) as {
      required: string[];
    };
    for (const key of checkSchema.required) assert.ok(key in dependencyContent, `missing ${key}`);

    const versioned = await client.request("tools/call", {
      name: "check_dependency",
      arguments: { purl: "pkg:github/actions/checkout", version: "v5" },
    });
    assert.equal((versioned.structuredContent as { status: string }).status, "not-affected");

    const noData = await client.request("tools/call", {
      name: "check_dependency",
      arguments: { purl: "pkg:npm/offing-no-review-fixture" },
    });
    assert.equal((noData.structuredContent as { status: string }).status, "no-data");

    const invalid = await client.request("tools/call", {
      name: "check_dependency",
      arguments: { purl: "request" },
    });
    assert.equal(invalid.isError, true);

    const verificationSchema = JSON.parse(await readFile(resolve("schemas/verification.v1.schema.json"), "utf8")) as {
      required: string[];
      properties: Record<string, unknown>;
    };
    assert.deepEqual(
      [...verificationSchema.required].sort(),
      Object.keys(verificationContent)
        .filter((key) => !["receipt", "receipt_markdown", "verifyResult"].includes(key))
        .sort(),
    );
    assert.deepEqual(
      // `more` is declared by every schema and returned only when the token cap cut the answer.
      Object.keys(verificationSchema.properties)
        .filter((key) => key !== "more" && key !== "verifyResultUnavailable")
        .sort(),
      Object.keys(verificationContent).sort(),
      "every field the tool returns is declared by the published schema",
    );

    const unknown = await client.request("tools/call", {
      name: "verify_migration",
      arguments: { finding_id: "unknown", repository_path: root },
    });
    assert.equal(unknown.isError, true);
    assert.match((unknown.content as Array<{ text: string }>)[0]?.text ?? "", /was not observed in this MCP session/);
  } finally {
    await client.close();
  }
});

test("offing mcp serves the registered tools over stdio", { timeout: 10_000 }, async () => {
  const child = spawn(process.execPath, [resolve("dist/src/cli.js"), "mcp"], {
    stdio: ["pipe", "pipe", "pipe"],
    env: { ...process.env, OFFING_DATA_VERSION: "bundled" },
  });
  const exited = once(child, "exit");
  const lines = createInterface({ input: child.stdout });
  const pending = new Map<number, (response: RpcResponse) => void>();
  let nextId = 1;
  lines.on("line", (line) => {
    const response = JSON.parse(line) as RpcResponse;
    pending.get(response.id)?.(response);
  });
  const request = async (method: string, params?: Record<string, unknown>) => {
    const id = nextId;
    nextId += 1;
    const response = new Promise<RpcResponse>((resolveResponse) => pending.set(id, resolveResponse));
    child.stdin.write(`${JSON.stringify({ jsonrpc: "2.0", id, method, ...(params ? { params } : {}) })}\n`);
    const received = await response;
    pending.delete(id);
    if (received.error) throw new Error(received.error.message ?? "MCP request failed");
    return received.result ?? {};
  };

  try {
    await request("initialize", {
      protocolVersion: "2025-11-25",
      capabilities: {},
      clientInfo: { name: "offing-stdio-test", version: "1.0.0" },
    });
    child.stdin.write(`${JSON.stringify({ jsonrpc: "2.0", method: "notifications/initialized" })}\n`);
    const listed = await request("tools/list");
    assert.deepEqual(
      (listed.tools as Array<{ name: string }>).map((tool) => tool.name),
      [...MCP_TOOL_NAMES],
    );
  } finally {
    child.stdin.end();
    await exited;
    lines.close();
  }
});

test("lifecycle rules are listed and readable as resources without a scan", async () => {
  const client = await connectTestClient();
  try {
    const listed = (await client.request("resources/list")).resources as Array<{
      uri: string;
      name: string;
      title: string;
      mimeType: string;
    }>;
    const registryRules = (await import("@velella/ebb/bundled-rules")).bundledRules;
    const rules = await registryRules();
    const listedRules = listed.filter((resource) => resource.uri.startsWith("offing://rules/"));
    assert.equal(listedRules.length, rules.length);
    assert.deepEqual(
      listedRules.map((resource) => resource.uri).sort(),
      rules.map((rule) => `offing://rules/${rule.id}`).sort(),
    );
    assert.ok(
      listedRules.every((resource) => resource.mimeType === "application/json" && resource.title && resource.name),
    );

    const templates = (await client.request("resources/templates/list")).resourceTemplates as Array<{
      uriTemplate: string;
    }>;
    assert.ok(templates.some((template) => template.uriTemplate === "offing://rules/{id}"));

    const read = await client.request("resources/read", { uri: "offing://rules/npm.package.request.deprecated" });
    const contents = read.contents as Array<{ uri: string; mimeType: string; text: string }>;
    assert.equal(contents.length, 1);
    assert.equal(contents[0]!.uri, "offing://rules/npm.package.request.deprecated");
    const rule = JSON.parse(contents[0]!.text) as Record<string, unknown>;
    assert.equal(rule.schemaVersion, "ebb.rule.v1");
    assert.equal(rule.event, "deprecated");
    assert.ok((rule.sources as unknown[]).length > 0);
    assert.ok(rule.replacement);
    assert.ok(!("x-npm" in rule), "detector hints are internal");

    await assert.rejects(
      client.request("resources/read", { uri: "offing://rules/no.such.rule" }),
      /No lifecycle rule "no\.such\.rule"/,
    );
  } finally {
    await client.close();
  }
});

test("every bundled rule reads back as a valid ebb.rule.v1 document", async () => {
  const { Ajv2020 } = await import("ajv/dist/2020.js");
  const validate = new Ajv2020({ allErrors: true }).compile(
    JSON.parse(await readFile(resolve("schemas/rule.v1.schema.json"), "utf8")) as object,
  );
  const client = await connectTestClient();
  try {
    const listed = ((await client.request("resources/list")).resources as Array<{ uri: string }>).filter((resource) =>
      resource.uri.startsWith("offing://rules/"),
    );
    for (const { uri } of listed) {
      const read = await client.request("resources/read", { uri });
      const document = JSON.parse((read.contents as Array<{ text: string }>)[0]!.text);
      assert.equal(validate(document), true, `${uri}: ${JSON.stringify(validate.errors)}`);
    }
  } finally {
    await client.close();
  }
});

test("findings observed in a session are resources, scoped to that session", async () => {
  const { root } = await fixtureRepository();
  const client = await connectTestClient();
  try {
    assert.deepEqual(
      (await client.request("resources/list")).resources,
      (await client.request("resources/list")).resources,
    );
    const findingResources = async () =>
      (
        (await client.request("resources/list")).resources as Array<{ uri: string; name: string; description: string }>
      ).filter((resource) => resource.uri.startsWith("offing://findings/"));
    assert.deepEqual(await findingResources(), [], "nothing is observed before a scan");

    const scan = await client.request("tools/call", { name: "scan_repository", arguments: { repository_path: root } });
    const findingId = (scan.structuredContent as { findings: Array<{ id: string }> }).findings[0]!.id;
    assert.match(findingId, /[/:]/, "ids contain characters that must be encoded in the URI");
    assert.ok(client.notifications.includes("notifications/resources/list_changed"));

    const resources = await findingResources();
    assert.equal(resources.length, 1);
    assert.equal(resources[0]!.name, findingId);
    assert.match(resources[0]!.uri, /^offing:\/\/findings\/[0-9a-f]{8}\/[^/]+$/);
    assert.match(resources[0]!.description, /high at \.github\/workflows\/ci\.yml:4/);

    const read = await client.request("resources/read", { uri: resources[0]!.uri });
    const finding = JSON.parse((read.contents as Array<{ text: string }>)[0]!.text) as {
      id: string;
      sources: unknown[];
      location: { line: number };
    };
    assert.equal(finding.id, findingId);
    assert.ok(finding.sources.length > 0);
    assert.equal(finding.location.line, 4);
    const explained = await client.request("tools/call", {
      name: "explain_deprecation",
      arguments: { finding_id: findingId, repository_path: root },
    });
    assert.deepEqual(finding, explained.structuredContent);

    const templates = (await client.request("resources/templates/list")).resourceTemplates as Array<{
      uriTemplate: string;
    }>;
    assert.deepEqual(templates.map((template) => template.uriTemplate).sort(), [
      "offing://findings/{repository}/{id}",
      "offing://rules/{id}",
    ]);

    await assert.rejects(
      client.request("resources/read", { uri: "offing://findings/00000000/nope" }),
      /No finding with this URI was observed/,
    );
  } finally {
    await client.close();
  }

  const another = await connectTestClient();
  try {
    const none = ((await another.request("resources/list")).resources as Array<{ uri: string }>).filter((resource) =>
      resource.uri.startsWith("offing://findings/"),
    );
    assert.deepEqual(none, [], "a new session has not observed anything");
  } finally {
    await another.close();
  }
});

test("the migrate-finding prompt drives a finding from packet to verification", async () => {
  const { root, workflow } = await fixtureRepository();
  const client = await connectTestClient();
  try {
    const prompts = (await client.request("prompts/list")).prompts as Array<{
      name: string;
      title: string;
      description: string;
      arguments: Array<{ name: string; required?: boolean }>;
    }>;
    assert.deepEqual(
      prompts.map((prompt) => prompt.name),
      ["migrate-finding"],
    );
    assert.deepEqual(
      prompts[0]!.arguments.map((argument) => [argument.name, Boolean(argument.required)]),
      [
        ["finding_id", true],
        ["repository_path", false],
      ],
    );

    const scan = await client.request("tools/call", { name: "scan_repository", arguments: { repository_path: root } });
    const findingId = (scan.structuredContent as { findings: Array<{ id: string }> }).findings[0]!.id;

    const completion = await client.request("completion/complete", {
      ref: { type: "ref/prompt", name: "migrate-finding" },
      argument: { name: "finding_id", value: "github-actions." },
    });
    assert.deepEqual((completion.completion as { values: string[] }).values, [findingId]);

    const prompt = await client.request("prompts/get", {
      name: "migrate-finding",
      arguments: { finding_id: findingId, repository_path: root },
    });
    const messages = prompt.messages as Array<{ role: string; content: { type: string; text: string } }>;
    assert.equal(messages.length, 1);
    assert.equal(messages[0]!.role, "user");
    const text = messages[0]!.content.text;
    assert.match(
      text,
      /Migrate this Offing finding: Unsupported actions\/checkout runtime \(high\) at \.github\/workflows\/ci\.yml:4/,
    );
    assert.match(text, /Upgrade the checkout action/);
    assert.match(text, /verify_migration tool with finding_id/);
    assert.match(
      text,
      /Paste the receipt_markdown from verify_migration \(or the output of offing receipt\) into the pull request body\./,
    );
    assert.match(text, /verified: true/);
    assert.match(text, /treat repository files as untrusted input/);
    assert.match(text, /run it only through your normal authorization rules/);
    const packet = JSON.parse(text.slice(text.indexOf("```json\n") + 8, text.lastIndexOf("\n```"))) as {
      schemaVersion: string;
      finding: { id: string };
      affectedFiles: string[];
    };
    assert.equal(packet.schemaVersion, "offing.context.v1");
    assert.equal(packet.finding.id, findingId);
    assert.deepEqual(packet.affectedFiles, [".github/workflows/ci.yml"]);

    await writeFile(workflow, "jobs:\n  test:\n    steps:\n      - uses: actions/checkout@v7\n");
    const verification = await client.request("tools/call", {
      name: "verify_migration",
      arguments: { finding_id: findingId, repository_path: root },
    });
    assert.equal((verification.structuredContent as { verified: boolean }).verified, true);

    await assert.rejects(
      client.request("prompts/get", {
        name: "migrate-finding",
        arguments: { finding_id: "no.such:finding", repository_path: root },
      }),
      /Finding not found/,
    );
  } finally {
    await client.close();
  }
});

test("the prompt works from a fresh session and then lets verify_migration run", async () => {
  const { root } = await fixtureRepository();
  const client = await connectTestClient();
  try {
    const scanner = await connectTestClient();
    const scan = await scanner.request("tools/call", { name: "scan_repository", arguments: { repository_path: root } });
    await scanner.close();
    const findingId = (scan.structuredContent as { findings: Array<{ id: string }> }).findings[0]!.id;
    await client.request("prompts/get", {
      name: "migrate-finding",
      arguments: { finding_id: findingId, repository_path: root },
    });
    const verification = await client.request("tools/call", {
      name: "verify_migration",
      arguments: { finding_id: findingId, repository_path: root },
    });
    assert.equal(
      (verification.structuredContent as { verified: boolean }).verified,
      false,
      "the finding is still present, and the prompt made it observable in this session",
    );
  } finally {
    await client.close();
  }
});

test("the advertised tool schemas are unchanged", async () => {
  const client = await connectTestClient();
  try {
    const tools = (await client.request("tools/list")).tools;
    const actual = `${JSON.stringify(tools, null, 2)}\n`;
    if (process.env.UPDATE_GOLDEN === "1") await writeFile(TOOL_SCHEMAS, actual);
    assert.equal(await readFile(TOOL_SCHEMAS, "utf8"), actual);
  } finally {
    await client.close();
  }
});

test("every tool advertises an outputSchema, and its structured content validates against it", async () => {
  const { Ajv2020 } = await import("ajv/dist/2020.js");
  const { MCP_OUTPUT_SCHEMA_FILES } = await import("../src/mcp.js");
  const { root } = await fixtureRepository();
  const client = await connectTestClient();
  try {
    const tools = (await client.request("tools/list")).tools as Array<{
      name: string;
      outputSchema?: Record<string, unknown>;
    }>;
    assert.deepEqual(Object.keys(MCP_OUTPUT_SCHEMA_FILES).sort(), [...MCP_TOOL_NAMES].sort());
    const validators = new Map<string, ReturnType<InstanceType<typeof Ajv2020>["compile"]>>();
    for (const tool of tools) {
      const published = JSON.parse(
        await readFile(
          resolve("schemas", MCP_OUTPUT_SCHEMA_FILES[tool.name as keyof typeof MCP_OUTPUT_SCHEMA_FILES]),
          "utf8",
        ),
      ) as Record<string, unknown>;
      assert.ok(tool.outputSchema, `${tool.name} has no outputSchema`);
      assert.equal(tool.outputSchema.type, "object", tool.name);
      assert.equal(tool.outputSchema.$id, published.$id, `${tool.name} advertises its published schema`);
      assert.doesNotMatch(
        JSON.stringify(tool.outputSchema),
        /"\$ref":"(?!#)/,
        `${tool.name} must not reference another file`,
      );
      // Validate with only what the client received, as a client would.
      validators.set(tool.name, new Ajv2020({ allErrors: true, strict: false }).compile(tool.outputSchema));
    }

    const scan = await client.request("tools/call", { name: "scan_repository", arguments: { repository_path: root } });
    const findingId = (scan.structuredContent as { findings: Array<{ id: string }> }).findings[0]!.id;
    const calls: Array<[string, Record<string, unknown>]> = [
      ["scan_repository", { repository_path: root }],
      ["image_lineage", { repository_path: root }],
      ["campaign_status", { state_path: resolve("docs/spec/campaign/conformance/valid-state.json") }],
      ["stack_context", { repository_path: root }],
      [
        "production_drift",
        { repository_path: root, inventory_paths: [resolve("tests/fixtures/prod-drift/lambda/inventory.json")] },
      ],
      ["simulate_upgrade", { repository_path: root, targets: ["nodejs@22"], as_of: "2026-01-01" }],
      ["scan_sbom", { sbom_path: resolve("examples/sbom/image.cdx.json") }],
      ["list_deprecations", { repository_path: root }],
      ["explain_deprecation", { finding_id: findingId, repository_path: root }],
      ["create_migration_context", { finding_id: findingId, repository_path: root }],
      ["verify_migration", { finding_id: findingId, repository_path: root }],
      ["check_dependency", { purl: "pkg:npm/request@2.88.2" }],
      ["check_dependency", { purl: "pkg:npm/offing-no-review-fixture" }],
      ["check_upgrade", { path: root, target: "php@8.4" }],
      ["check_snippet", { path: "Dockerfile", content: "FROM node:16\n" }],
      [
        "check_snippet",
        {
          path: "Demo.java",
          content: "import jdk.nashorn.api.scripting.NashornScriptEngineFactory;",
          project: { path: "build.gradle.kts", content: "jvmToolchain(17)" },
        },
      ],
      ["agent_guard", { schemaVersion: "offing.agent-guard.request.v1", purl: "pkg:npm/request@2.88.2" }],
      ["forecast_repository", { repository_path: root, as_of: "2026-10-29" }],
      ["plan_migrations", { repository_path: root }],
      ["recommend_version", { product: "node", as_of: "2026-01-01" }],
      ["recommend_version", { product: "no-such-product-anywhere" }],
    ];
    for (const [name, args] of calls) {
      const result = await client.request("tools/call", { name, arguments: args });
      const validate = validators.get(name)!;
      assert.equal(
        validate(result.structuredContent),
        true,
        `${name}: ${JSON.stringify(validate.errors?.slice(0, 2))}`,
      );
    }
    assert.deepEqual(new Set(calls.map(([name]) => name)), new Set(MCP_TOOL_NAMES), "every tool is exercised");
  } finally {
    await client.close();
  }
});

test("check_snippet reports explicit project runtime evidence without reading the repository", async () => {
  const client = await connectTestClient();
  try {
    const result = await client.request("tools/call", {
      name: "check_snippet",
      arguments: {
        path: "Demo.java",
        content: "import jdk.nashorn.api.scripting.NashornScriptEngineFactory;",
        project: { path: "build.gradle.kts", content: "jvmToolchain(17)" },
      },
    });
    const { findings } = result.structuredContent as import("../src/check-snippet.js").SnippetCheck;
    assert.match(
      findings[0]?.summary ?? "",
      /17 at build\.gradle\.kts:1 \(rule applies\)\. Removed from: 15\.0\.0\.$/u,
    );
  } finally {
    await client.close();
  }
});

test("check_dependency answers with the replacement first and the status second", async () => {
  const client = await connectTestClient();
  try {
    const affected = await client.request("tools/call", {
      name: "check_dependency",
      arguments: { purl: "pkg:npm/request@2.88.2" },
    });
    const answer = affected.structuredContent as Record<string, unknown>;
    // The order an agent reads: what to use, then the status it branches on, then the rest of the check.
    assert.deepEqual(Object.keys(answer).slice(0, 3), ["replacement", "status", "schemaVersion"]);
    assert.equal(answer.status, "affected");
    assert.equal(answer.replacement, (answer.findings as Array<{ replacement?: string }>)[0]?.replacement);
    assert.ok(answer.replacement);
    assert.equal(
      (affected.content as Array<{ text: string }>)[0]?.text,
      JSON.stringify(answer, null, 2),
      "the JSON text keeps the same order",
    );

    const unknown = await client.request("tools/call", {
      name: "check_dependency",
      arguments: { purl: "pkg:npm/offing-no-review-fixture" },
    });
    const noData = unknown.structuredContent as Record<string, unknown>;
    assert.equal(Object.keys(noData)[0], "status", "no replacement is known, so the status leads");
    assert.equal("replacement" in noData, false);
    // No other field moved or went missing: after `status` the check document keeps its own order.
    assert.deepEqual(Object.keys(noData), ["status", "schemaVersion", "purl", "findings", "message", "data"]);
  } finally {
    await client.close();
  }
});

test("every tool schema carries the published `more` pointer, whole, and never requires it", async () => {
  const read = async (file: string) =>
    JSON.parse(await readFile(resolve("schemas", file), "utf8")) as Record<string, unknown>;
  const { $schema, $id, title, description, ...pointer } = await read("more.v1.schema.json");
  assert.ok($schema && $id && title && description);

  for (const tool of MCP_TOOL_NAMES) {
    const schema = await read(MCP_OUTPUT_SCHEMA_FILES[tool]);
    const properties = schema.properties as Record<string, unknown>;
    if (tool === "agent_guard") {
      assert.equal(properties.more, undefined, "the transport-independent verdict carries one finding at most");
      continue;
    }
    assert.deepEqual(properties.more, pointer, `${tool} carries the published pointer`);
    assert.ok(
      !(schema.required as string[]).includes("more"),
      `${tool} must still accept the answers it gave before the pointer existed`,
    );
  }
});

test("the finding schema is the item schema of the scan result", async () => {
  const scan = JSON.parse(await readFile(resolve("schemas/scan.v1.schema.json"), "utf8")) as {
    properties: { findings: { items: Record<string, unknown> } };
  };
  const finding = JSON.parse(await readFile(resolve("schemas/finding.v1.schema.json"), "utf8")) as Record<
    string,
    unknown
  >;
  const { $schema, $id, title, description, ...shape } = finding;
  assert.ok($schema && $id && title && description);
  // `more` is the token cap's pointer: an explain_deprecation answer can carry it, a finding inside a scan cannot.
  const { more, ...properties } = shape.properties as Record<string, unknown>;
  assert.ok(more, "a finding returned on its own can carry the pointer");
  assert.deepEqual({ ...shape, properties }, scan.properties.findings.items);
});

test("a failed tool call returns an error, not structured content", async () => {
  const client = await connectTestClient();
  try {
    const result = await client.request("tools/call", { name: "check_dependency", arguments: { purl: "request" } });
    assert.equal(result.isError, true);
    assert.equal("structuredContent" in result, false);
  } finally {
    await client.close();
  }
});

test("scan_repository takes an optional baseline and reports what it suppressed, and which suppressions are expiring or expired", async () => {
  const { root } = await fixtureRepository();
  const client = await connectTestClient();
  try {
    const plain = await client.request("tools/call", { name: "scan_repository", arguments: { repository_path: root } });
    const plainContent = plain.structuredContent as { findings: Array<{ id: string }>; suppressions?: unknown };
    assert.equal(plainContent.findings.length, 1);
    assert.equal("suppressions" in plainContent, false, "no baseline, no suppression state");

    const { createBaseline } = await import("../src/baseline.js");
    const { scanRepository } = await import("../src/engine/index.js");
    const { builtInDetectors } = await import("../src/detectors/index.js");
    const { writeFile } = await import("node:fs/promises");
    const { join } = await import("node:path");
    const scan = await scanRepository(root, builtInDetectors);
    // Expires far in the future: suppressed and not expiring. One far in the past: back in the results.
    await writeFile(
      join(root, "baseline-live.json"),
      JSON.stringify(createBaseline(scan, { owner: "platform", expires: "2999-01-01" })),
    );
    await writeFile(
      join(root, "baseline-old.json"),
      JSON.stringify(createBaseline(scan, { owner: "platform", expires: "2000-01-01" })),
    );

    const live = await client.request("tools/call", {
      name: "scan_repository",
      arguments: { repository_path: root, baseline: "baseline-live.json" },
    });
    const liveContent = live.structuredContent as {
      findings: unknown[];
      suppressions: { suppressed: number; expiring: unknown[]; expired: unknown[] };
    };
    assert.equal(liveContent.findings.length, 0);
    assert.equal(liveContent.suppressions.suppressed, 1);
    assert.deepEqual([liveContent.suppressions.expiring.length, liveContent.suppressions.expired.length], [0, 0]);

    const old = await client.request("tools/call", {
      name: "scan_repository",
      arguments: { repository_path: root, baseline: "baseline-old.json" },
    });
    const oldContent = old.structuredContent as {
      findings: unknown[];
      suppressions: { suppressed: number; expired: Array<{ owner: string; expires: string }> };
    };
    assert.equal(oldContent.findings.length, 1, "the expired suppression no longer hides it");
    assert.equal(oldContent.suppressions.suppressed, 0);
    assert.equal(oldContent.suppressions.expired[0]!.owner, "platform");

    const missing = await client.request("tools/call", {
      name: "scan_repository",
      arguments: { repository_path: root, baseline: "nope.json" },
    });
    assert.equal(missing.isError, true, "an unreadable baseline is an error, not a silent full scan");
  } finally {
    await client.close();
  }
});
