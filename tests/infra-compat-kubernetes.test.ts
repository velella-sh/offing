import assert from "node:assert/strict";
import test from "node:test";

import { findIncompatibilities } from "../src/compat-check/evaluate.js";
import { repository } from "./temp-repository.js";

const cluster = 'resource "google_container_cluster" "main" {\n  min_master_version = "1.36"\n}\n';

test("infra-compat: a skewed kubelet is reported with both locations and the source", async (t) => {
  const root = await repository(t, {
    "infra/main.tf": `${cluster}resource "google_container_node_pool" "pool" {\n  version = "1.30"\n}\n`,
  });
  const [found, ...rest] = await findIncompatibilities(root);
  assert.deepEqual(rest, []);
  assert.equal(found?.domain, "kubernetes");
  assert.deepEqual(found?.subject.location, { path: "infra/main.tf", line: 5 });
  assert.deepEqual(found?.requires.location, { path: "infra/main.tf", line: 2 });
  assert.match(found?.source.url ?? "", /version-skew/);
});

test("infra-compat: one known component, or two control planes and an outside client, yield nothing", async (t) => {
  assert.deepEqual(await findIncompatibilities(await repository(t, { "infra/main.tf": cluster })), []);
  const two = await repository(t, {
    "a/main.tf": cluster,
    "b/main.tf": cluster.replace("1.36", "1.30"),
    "ci/Dockerfile": "FROM bitnami/kubectl:1.30\n",
  });
  assert.deepEqual(await findIncompatibilities(two), []);
});
