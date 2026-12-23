import { test } from "node:test";

import { assertConforms, fixersInPart } from "./fix-conformance-cases.js";

for (const id of fixersInPart(1)) {
  test(`${id}: fixtures conform under the planning guard`, () => assertConforms(id));
}
