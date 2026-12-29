import assert from "node:assert/strict";
import { test } from "node:test";

import { isPulledIn } from "../src/domain.js";

test("a chain of local CI files is not a pulled-in dependency", () => {
  assert.equal(isPulledIn({}), false);
  assert.equal(isPulledIn({ dependencyPath: [".github/workflows/push.yml", "./.github/workflows/build.yml"] }), false);
  assert.equal(isPulledIn({ dependencyPath: [".github/workflows/push.yml", "$/.github/actions/setup"] }), false);
  assert.equal(isPulledIn({ dependencyPath: ["request"] }), true);
  assert.equal(isPulledIn({ dependencyPath: [".github/workflows/push.yml", "owner/action@v1"] }), true);
});
