// Tests of the envelope drawing (CamCraftLabs#278): its rows, labels, costly colour on a tight
// axis, and the bar geometry. Node 20 or later, no packages.
// Usage: node --test crates/machinability-web/web/envelope.test.mjs

import assert from "node:assert/strict";
import test from "node:test";
import { TIGHT, boxSize, labelText, nearAxes, overAxes } from "./boxes.js";
import { COSTLY, drawEnvelope, envelopeRows, layout } from "./envelope.js";

// The `envelope` of the analysis (src/near.rs) for a 330 x 100 x 120 mm part on a 356 x 300 x 300
// travel, 60 mm vise, 100 mm tool and holder.
const e = {
  travel: [356, 300, 300],
  part: [330, 100, 120],
  axes: [0, 1, 2],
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

test("the drawing has a bar per axis with its words, and goes when there is no envelope", (ctx) => {
  const element = (tag) => ({
    tag, attrs: {}, children: [], textContent: "",
    setAttribute(k, v) { this.attrs[k] = v; },
    append(...list) { this.children.push(...list); },
    replaceChildren(...list) { this.children = list; },
  });
  globalThis.document = { createElementNS: (_ns, tag) => element(tag) };
  ctx.after(() => delete globalThis.document);
  const svg = element("svg");
  const holder = { hidden: true, querySelector: () => svg };
  drawEnvelope(holder, e);
  const rows = svg.children.filter((n) => n.tag === "g");
  assert.deepEqual([holder.hidden, rows.map((g) => g.attrs["data-axis"])], [false, ["X", "Y", "Z"]]);
  assert.equal(rows[0].children[0].textContent, "X: 330 mm of 356 mm, 93%");
  assert.equal(svg.children.at(-1).textContent, "Box: the travel. Dashed line: 70%, past which points come off.");
  drawEnvelope(holder, null);
  assert.deepEqual([holder.hidden, svg.children], [true, []]);
});

test("the 3D envelope box gets the tight axes on the file's axes, with the share in the label", () => {
  const n = nearAxes(e);
  assert.deepEqual(n, {
    turned: false,
    axis: [0, 1, 2],
    size: [356, 300, 300],
    tight: [true, false, true],
    share: e.share,
    used: [330, 100, 280],
  });
  assert.equal(nearAxes(null), null);
  assert.deepEqual(boxSize("envelope", [356, 300, 300], n), [356, 300, 300]);
  assert.equal(labelText("envelope", 0, [356, 300, 300], [330, 100, 120], n), "X 356 mm, part 330 (93%)");
  assert.equal(labelText("envelope", 1, [356, 300, 300], [330, 100, 120], n), "Y 300 mm");
  // Review of PR #303: the Z share counts the workholding and the tool, and the label says so
  assert.equal(labelText("envelope", 2, [356, 300, 300], [330, 100, 120], n), "Z 300 mm, part 120 + workholding + tool = 280 (93%)");
  // the costly colour of the 3D lines is the drawing's #e69f00
  assert.deepEqual(TIGHT.map((x) => Math.round(x * 255)), [0xe6, 0x9f, 0x00]);
});

// Review of PR #303: the case of the near.rs test, a 50 x 90 part on a 100 x 60 travel. The rule
// turns it: machine X holds the part's 90 (90 %), machine Y its 50 (83 %).
test("a turned part: the envelope box is turned with it, and each share sits by its own travel", () => {
  const t = {
    travel: [100, 60, 500],
    part: [90, 50, 10],
    axes: [1, 0, 2],
    turned: true,
    workholding: 0,
    tool: 0,
    z_used: 10,
    z_room: 490,
    share: [0.9, 50 / 60, 0.02],
    threshold: 0.7,
    tight: [true, true, false],
  };
  const n = nearAxes(t);
  assert.deepEqual(n.axis, [1, 0, 2], "machine Y lies along the file's X");
  const size = boxSize("envelope", t.travel, n);
  assert.deepEqual(size, [60, 100, 500], "the box is turned with the part");
  assert.deepEqual(boxSize("stock", [80, 50, 40], n), [80, 50, 40], "the stock box is not turned");
  const filePart = [50, 90, 10];
  // the part fits the turned box on every axis, so nothing is drawn OVER where the rule says costly
  assert.deepEqual(overAxes(filePart, size), [false, false, false]);
  assert.equal(labelText("envelope", 0, size, filePart, n), "Y (rotated) 60 mm, part 50 (83%)");
  assert.equal(labelText("envelope", 1, size, filePart, n), "X (rotated) 100 mm, part 90 (90%)");
  assert.equal(labelText("envelope", 2, size, filePart, n), "Z (rotated) 500 mm");
  // the Stock box keeps the file's letters and has no "(rotated)" note
  assert.equal(labelText("stock", 0, [80, 50, 40], filePart), "Stock X 80 mm");
});

// Review of PR #303 (NIT): a part the rule did not turn has no "(rotated)" note on the envelope.
test("an envelope that is not turned has no turned note", () => {
  const n = nearAxes({ ...e, tight: [false, false, false] });
  assert.equal(labelText("envelope", 0, [356, 300, 300], [100, 100, 120], n), "X 356 mm");
});

// CamCraftLabs#1642: a bar of 400 x 60 x 40 with its right side up stands 400 mm high in 350 mm of Z.
test("with another side up the envelope box stands round the part as the machine has it", () => {
  const n = nearAxes({ ...e, travel: [500, 300, 350], part: [40, 60, 400], axes: [2, 1, 0], tight: [false, false, false] });
  const size = boxSize("envelope", [500, 300, 350], n);
  assert.deepEqual(size, [350, 300, 500]);
  assert.deepEqual(overAxes([400, 60, 40], size), [true, false, false]);
  assert.equal(labelText("envelope", 0, size, [400, 60, 40], n), "Z (rotated) 350 mm, part 400");
});
