import assert from "node:assert/strict";
import test from "node:test";

import { findIncompatibilities } from "../src/compat-check/evaluate.js";
import { repository } from "./temp-repository.js";

const image = "FROM pytorch/pytorch:2.4.0-cuda12.1-cudnn9-runtime\n";

test("infra-compat: a driver older than the framework needs is reported with both locations", async (t) => {
  const root = await repository(t, { Dockerfile: `${image}RUN apt-get install -y nvidia-driver-450\n` });
  const found = await findIncompatibilities(root);
  const pair = found.find((entry) => entry.subject.purl === "pkg:pypi/torch");
  assert.equal(pair?.domain, "gpu");
  assert.deepEqual(pair?.subject.location, { path: "Dockerfile", line: 1 });
  assert.deepEqual(pair?.requires.location, { path: "Dockerfile", line: 2 });
});

test("infra-compat: an unknown driver version stays unknown", async (t) => {
  assert.deepEqual(await findIncompatibilities(await repository(t, { Dockerfile: image })), []);
});
