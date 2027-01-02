// Tests of design-step.js (CamCraftLabs#430), with a stand-in for the design reader. Node 20 or later,
// no packages. Usage: node --test crates/machinability-web/web/design-step.test.mjs

import assert from "node:assert/strict";
import test from "node:test";
import { createToStep } from "./design-step.js";

const reader = {
  createDesignReader: () => ({
    toStep: async (bytes, say) => {
      say({ phase: "read" });
      return { ok: true, step: bytes };
    },
  }),
  progressText: (name, p) => `${p.phase} ${name}`,
};

test("the reader is loaded with the first design, once for all designs", async () => {
  let loads = 0;
  const toStep = createToStep(async () => ((loads += 1), reader));
  assert.equal(loads, 0, "nothing is loaded before a design");
  const said = [];
  assert.deepEqual(await toStep("a.sc", [1], (write) => said.push(write())), { ok: true, step: [1] });
  assert.deepEqual(await toStep("b.sc", [2], (write) => said.push(write())), { ok: true, step: [2] });
  assert.equal(loads, 1);
  assert.deepEqual(said, ["read a.sc", "read b.sc"]);
});

test("a reader that does not load is a plain error, and the next design tries again", async () => {
  let loads = 0;
  const toStep = createToStep(async () => {
    loads += 1;
    if (loads === 1) throw new TypeError("no answer");
    return reader;
  });
  const r = await toStep("a.sc", [1], () => {});
  assert.deepEqual([r.ok, String(r.error)], [false, "the design reader did not load (no answer)"]);
  assert.equal((await toStep("a.sc", [1], () => {})).ok, true);
});
