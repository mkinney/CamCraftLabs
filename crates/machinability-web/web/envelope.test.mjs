// Tests of the envelope drawing (CamCraftLabs#278): its rows, labels, costly colour on a tight
// axis, and the bar geometry. Node 20 or later, no packages.
// Usage: node --test crates/machinability-web/web/envelope.test.mjs

import assert from "node:assert/strict";
import test from "node:test";
import { TIGHT, labelText, nearAxes } from "./boxes.js";
import { COSTLY, envelopeRows, layout } from "./envelope.js";

// The `envelope` of the analysis (src/near.rs) for a 330 x 100 x 120 mm part on a 356 x 300 x 300
// travel, 60 mm vise, 100 mm tool and holder.
const e = {
  travel: [356, 300, 300],
  part: [330, 100, 120],
  turned: false,
  workholding: 60,
  tool: 100,
  z_used: 280,
  z_room: 120,
  share: [330 / 356, 100 / 300, 280 / 300],
  threshold: 0.7,
  tight: [true, false, true],
};

test("one row per axis; the tight axes are in the costly colour", () => {
  const rows = envelopeRows(e);
  assert.deepEqual(rows.map((r) => r.axis), ["X", "Y", "Z"]);
  assert.deepEqual(rows.map((r) => r.tight), [true, false, true]);
  assert.equal(rows[0].segments[0].colour, COSTLY);
  assert.notEqual(rows[1].segments[0].colour, COSTLY);
  assert.ok(rows[2].segments.every((s) => s.colour === COSTLY));
});

test("the labels name the axis and the share, and on Z the room for the tool", () => {
  const rows = envelopeRows(e);
  assert.equal(rows[0].label, "X: 330 mm of 356 mm, 93%");
  assert.match(rows[2].label, /^Z: 280 mm of 300 mm, 93% \(workholding 60 mm \+ part 120 mm \+ tool and holder 100 mm\)/);
  assert.match(rows[2].label, /120 mm above the part for the tool, 20 mm to spare$/);
  const short = envelopeRows({ ...e, tool: 150, z_used: 330, share: [e.share[0], e.share[1], 1.1] });
  assert.match(short[2].label, /30 mm short$/);
});

test("Z stacks workholding, part and tool; a row past its travel still fits the width", () => {
  const z = envelopeRows(e)[2];
  assert.deepEqual(z.segments.map((s) => [s.kind, s.mm]), [["workholding", 60], ["part", 120], ["tool", 100]]);
  const l = layout(z, 600);
  assert.equal(l.travelW, 600);
  assert.deepEqual(l.segments.map((s) => Math.round(s.x)), [0, 120, 360]);
  const over = layout({ ...z, used: 400 }, 600);
  assert.equal(over.travelW, 450, "the travel box is shorter than the bar that overflows it");
});

test("the 3D envelope box gets the tight axes on the file's axes, with the share in the label", () => {
  assert.deepEqual(nearAxes(e), { tight: [true, false, true], share: e.share });
  // a part turned a quarter turn: machine X is the file's Y
  const turned = nearAxes({ ...e, turned: true });
  assert.deepEqual(turned.tight, [false, true, true]);
  assert.deepEqual(turned.share, [e.share[1], e.share[0], e.share[2]]);
  assert.equal(nearAxes(null), null);
  assert.equal(labelText("envelope", 0, [356, 300, 300], [330, 100, 120], 330 / 356), "X 356 mm, part 330 (93%)");
  assert.equal(labelText("envelope", 1, [356, 300, 300], [330, 100, 120]), "Y 300 mm");
  // the costly colour of the 3D lines is the drawing's #e69f00
  assert.deepEqual(TIGHT.map((x) => Math.round(x * 255)), [0xe6, 0x9f, 0x00]);
});
