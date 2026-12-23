import assert from "node:assert/strict";
import { appendFile, cp, mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { test, type TestContext } from "node:test";
import { checkDemoCaptions, renderTapeCaptions, writeDemoCaptions } from "../tools/demo-captions.js";
import { captionFiles, renderDemoManifest, verifyDemoManifest } from "../tools/demo-manifest.js";

const root = resolve(import.meta.dirname, "../..");
const manifest = "docs/demos/manifest.json";

test("the recorded release manifest is deterministic and matches its tapes and media", async () => {
  const tracked = await readFile(join(root, manifest), "utf8");
  const version = JSON.parse(tracked).offingVersion;
  assert.equal(await renderDemoManifest(root, version), tracked);
  assert.equal(await renderDemoManifest(root, version), tracked);
  await verifyDemoManifest(root, version);
});

async function demoFixture(t: TestContext): Promise<string> {
  const fixture = await mkdtemp(join(tmpdir(), "offing-demo-manifest-"));
  t.after(() => rm(fixture, { recursive: true, force: true }));
  for (const directory of ["demos", "docs/assets/demos", "docs/demos"]) {
    const target = join(fixture, directory);
    await mkdir(target, { recursive: true });
    await cp(join(root, directory), target, { recursive: true });
  }
  return fixture;
}

test("acc-demo-tapes checks untracked, missing, changed, and oversized media in both directories", async (t) => {
  const fixture = await demoFixture(t);
  const tracked = await readFile(join(root, manifest), "utf8");
  const version = JSON.parse(tracked).offingVersion;
  await assert.rejects(verifyDemoManifest(fixture, "9.9.9"), /recorded .+, expected 9\.9\.9/u);
  for (const directory of ["docs/demos", "docs/assets/demos"]) {
    const untracked = `${directory}/unexpected.gif`;
    await writeFile(join(fixture, untracked), "synthetic untracked asset");
    await assert.rejects(verifyDemoManifest(fixture, version), Error(`Untracked demo media: ${untracked}.`));
    await rm(join(fixture, untracked));

    const path = `${directory}/forecast.gif`;
    const local = join(fixture, path);
    await rm(local);
    await assert.rejects(verifyDemoManifest(fixture, version), Error(`Missing demo media: ${path}.`));
    await cp(join(root, path), local);
    await appendFile(local, "changed");
    await assert.rejects(
      verifyDemoManifest(fixture, version),
      Error(`Demo manifest is stale. Changed files: ${path}.`),
    );
    await writeFile(local, Buffer.alloc(3_000_000));
    await assert.rejects(verifyDemoManifest(fixture, version), /GIF must be smaller than 3 MB/u);
    await cp(join(root, path), local);
  }

  const archived = "docs/assets/demos/check.gif";
  await appendFile(join(fixture, archived), "changed historical capture");
  await assert.rejects(renderDemoManifest(fixture, version), /Supplemental media differs from its recorded source/u);
  await cp(join(root, archived), join(fixture, archived));

  await appendFile(join(fixture, "demos/guard.tape"), "# updated\n");
  await assert.rejects(verifyDemoManifest(fixture, version), /Changed files: demos\/guard\.tape/u);
  await writeFile(join(fixture, manifest), await renderDemoManifest(fixture, version));
  await verifyDemoManifest(fixture, version);
});

test("acc-demo-tapes reproducibly generates exact captions and rejects changed cues", async (t) => {
  await checkDemoCaptions(root, captionFiles);
  const fixture = await demoFixture(t);
  await appendFile(join(fixture, "docs/demos/guard.srt"), "stale caption");
  await assert.rejects(checkDemoCaptions(fixture, captionFiles), /docs\/demos\/guard\.srt/u);
  await writeDemoCaptions(fixture, captionFiles);
  await checkDemoCaptions(fixture, captionFiles);
  for (const { output } of captionFiles) {
    assert.deepEqual(await readFile(join(fixture, output)), await readFile(join(root, output)));
  }
  assert.throws(
    () => renderTapeCaptions("# Caption 00:00:02,000 --> 00:00:01,000\n# | Invalid reverse cue\n"),
    /Invalid caption cue 1/u,
  );
});

test("every media link on the demos page resolves to a verified manifest entry", async () => {
  await verifyDemoManifest(root);
  const page = await readFile(join(root, "docs/demos/README.md"), "utf8");
  const inventory = JSON.parse(await readFile(join(root, manifest), "utf8")) as {
    recordings: { outputs: { path: string }[] }[];
    supplemental: { path: string }[];
  };
  const pageLinks = new Set(
    [...page.matchAll(/\]\(([\w.-]+\.(?:gif|mp4|srt))\)/gu)].map((match) => `docs/demos/${match[1]}`),
  );
  for (const { path } of [...inventory.recordings.flatMap(({ outputs }) => outputs), ...inventory.supplemental]) {
    if (path.startsWith("docs/demos/")) assert.ok(pageLinks.delete(path), `Missing demo link for ${path}`);
  }
  assert.deepEqual([...pageLinks], []);
});

test("every README GIF is an existing file of the recorded release or of one labelled candidate", async () => {
  await verifyDemoManifest(root);
  const readme = await readFile(join(root, "README.md"), "utf8");
  const [released = "", candidate = ""] = readme.split("### Not yet published");
  const inventory = JSON.parse(await readFile(join(root, manifest), "utf8")) as {
    recordings: { outputs: { path: string }[] }[];
    supplemental: { path: string; kind: string; sourceRevision: string }[];
  };
  const gifs = (text: string) => [...text.matchAll(/\/main\/(docs\/[\w./-]+\.gif)/gu)].map((match) => match[1] ?? "");
  const recorded = new Set(inventory.recordings.flatMap(({ outputs }) => outputs.map(({ path }) => path)));
  assert.ok(gifs(released).length > 0);
  assert.equal(
    gifs(readme).length,
    [...readme.matchAll(/\.gif\b/gu)].length,
    "README GIF outside the checked URL form",
  );
  // verifyDemoManifest ties every recording to the one `offingVersion` and to its file.
  for (const path of gifs(released)) assert.ok(recorded.has(path), `${path} is not a release recording`);
  const revisions = gifs(candidate).map((path) => {
    const entry = inventory.supplemental.find((item) => item.path === path);
    if (recorded.has(path)) return undefined;
    assert.equal(entry?.kind, "candidate", `${path} is not a recorded candidate`);
    return entry.sourceRevision;
  });
  assert.ok(new Set(revisions.filter(Boolean)).size <= 1, "README candidate GIFs come from different builds");
});

test("the tapes behind the README GIFs share one frame, theme and font", async () => {
  const readme = await readFile(join(root, "README.md"), "utf8");
  const style = async (name: string) =>
    (await readFile(join(root, `demos/${name}.tape`), "utf8"))
      .split("\n")
      .filter((line) => /^Set (?!Height|Framerate|TypingSpeed)/u.test(line))
      .sort();
  const names = [...readme.matchAll(/\/main\/docs\/[\w./-]*?([\w-]+)\.gif/gu)].map((match) => match[1] ?? "");
  const expected = await style("guard");
  for (const name of names) assert.deepEqual(await style(name), expected, `demos/${name}.tape`);
});
