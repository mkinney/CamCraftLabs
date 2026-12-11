// Unit tests of the label check of svg-labels.mjs (CamCraftLabs#297): what counts as past the
// viewBox and as an overlap, without a browser. Original code.

import assert from "node:assert/strict";
import { test } from "node:test";
import { faults } from "./svg-labels.mjs";

const label = (text, x0, y0, x1, y1) => ({ text, x0, y0, x1, y1 });
const pic = (...labels) => ({ root: "svg", viewBox: [0, 0, 240, 150], labels });

test("labels inside and apart pass", () => {
  assert.deepEqual(faults(pic(label("a", 10, 10, 60, 23), label("b", 60, 10, 120, 23), label("c", 0, 137, 240, 150))), []);
});

test("a label past any edge fails", () => {
  for (const l of [label("r", 130, 114, 245.6, 127), label("l", -1, 10, 40, 23), label("t", 10, -0.5, 40, 12), label("b", 10, 140, 40, 151)]) {
    const f = faults(pic(l));
    assert.equal(f.length, 1, l.text);
    assert.match(f[0], /runs past the viewBox 0 0 240 150/);
  }
});

test("overlapping labels fail once per pair", () => {
  const f = faults(pic(label("a", 20, 30, 80, 43), label("b", 40, 34, 110, 47), label("c", 150, 30, 200, 43)));
  assert.equal(f.length, 1);
  assert.match(f[0], /"a" .* overlaps "b"/);
});

test("a picture without a viewBox fails", () => {
  assert.deepEqual(faults({ root: "svg", viewBox: [0, 0, 0, 0], labels: [] }), ["no svg root with a viewBox"]);
  assert.deepEqual(faults({ root: "html", viewBox: null, labels: [] }), ["no svg root with a viewBox"]);
});
