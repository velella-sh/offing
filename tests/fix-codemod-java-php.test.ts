import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { join } from "node:path";
import { after, test } from "node:test";

import { fixtureFiles } from "../src/fix/kit/fixture.js";
import { applyPatches, cleanup, plan } from "./codemod-helpers.js";

after(cleanup);

test("javax-jakarta leaves a Spring Boot 2 build and a build without Spring Boot alone", async () => {
  const java = "import javax.persistence.Entity;\n\n@Entity\nclass A {}\n";
  const gradle = (version: string) => `plugins {\n  id 'org.springframework.boot' version '${version}'\n}\n`;
  for (const build of [gradle("2.7.18"), "plugins {\n  id 'java'\n}\n"]) {
    const { patches, refusals } = await plan({ "build.gradle": build, "A.java": java }, "javax-jakarta");
    assert.deepEqual([patches, refusals], [[], []]);
  }
  const mixed = await plan(
    { "a/build.gradle": gradle("2.7.18"), "b/build.gradle": gradle("3.5.0"), "A.java": java },
    "javax-jakarta",
  );
  assert.deepEqual(mixed.patches, []);
  assert.match(mixed.refusals[0]?.reason ?? "", /both Spring Boot 2 and 3/);
});

test("javax-jakarta edits Gradle coordinates and Kotlin imports", async () => {
  const { root, patches, refusals } = await plan(
    {
      "build.gradle.kts":
        'plugins { id("org.springframework.boot") version "3.5.0" }\ndependencies {\n  implementation("javax.inject:javax.inject:1")\n  // "javax.inject:javax.inject:1"\n}\n',
      "A.kt": "import javax.inject.Inject\nimport javax.sql.DataSource\n",
    },
    "javax-jakarta",
  );
  await applyPatches(root, patches);
  assert.match(await readFile(join(root, "build.gradle.kts"), "utf8"), /"jakarta\.inject:jakarta\.inject-api:2\.0\.1"/);
  assert.equal(
    await readFile(join(root, "A.kt"), "utf8"),
    "import jakarta.inject.Inject\nimport javax.sql.DataSource\n",
  );
  assert.deepEqual(refusals, []);
});

test("php-8 keeps a polyfill's calls, methods, text, and HTML", async () => {
  const code = [
    "<p>it's $a{0} and each(x)</p>",
    "<?php",
    "function money_format($f, $n) { return $n; }",
    "echo money_format('%i', 1), $rows->each(fn ($r) => $r), Arr::each($rows), \"is_real(1)\";",
    "// $a{0} is_real($a)",
    "switch ($a) { case 1: break; }",
    "echo implode(',', $a), $object->{$name};",
    "",
  ].join("\n");
  const { patches, refusals } = await plan({ "page.php": code, "vendor/x.php": "<?php echo $a{0};\n" }, "php-8");
  assert.deepEqual([patches, refusals], [[], []]);
});

test("php-8 reads past a closing tag written in a comment or a string", async () => {
  const code = "<?php\n/** <?php ?> */\n$end = '?>';\necho $a{0}; ?><b>{0}</b><?= $b{1} ?>\n";
  const { root, patches } = await plan({ "a.php": code }, "php-8");
  await applyPatches(root, patches);
  assert.equal(await readFile(join(root, "a.php"), "utf8"), code.replace("$a{0}", "$a[0]").replace("$b{1}", "$b[1]"));
});

test("javax-jakarta keeps the annotation artifact that generated gRPC code needs", async () => {
  const build =
    'plugins {\n  id "org.springframework.boot" version "3.5.0"\n  id "com.google.protobuf" version "0.9.4"\n}\ndependencies {\n  implementation "javax.annotation:javax.annotation-api:1.3.2"\n}\n';
  const { patches, refusals } = await plan({ "build.gradle": build }, "javax-jakarta");
  assert.deepEqual(patches, []);
  assert.match(refusals[0]?.reason ?? "", /generated gRPC code/);
});

// Conformance plans in a guarded child that coverage does not see, so the same trees are planned here too.
test("the Java and PHP fixtures plan in process", async () => {
  for (const [id, name] of [
    ["javax-jakarta", "spring-boot-3"],
    ["php-8", "removals"],
  ] as const) {
    const before = await fixtureFiles(join("tests/fixtures/codemods", id, name, "before"), true);
    const files = Object.fromEntries([...before].map(([path, bytes]) => [path, bytes.toString("utf8")]));
    const { patches } = await plan(files, id);
    assert.ok(patches.length > 0, id);
  }
});
