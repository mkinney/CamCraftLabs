// Tests of the machine picker's list logic and the box geometry of the 3D view (CamCraftLabs#276),
// on the real data/machinability/machines.json. Node 20 or later, no packages.
// Usage: node --test crates/machinability-web/web/machines.test.mjs

import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";
import { boxEdges, labelText, overAxes } from "./boxes.js";
import { about, choices, coolantAfterPick, makers, matches, travelField, travelText } from "./machines.js";

const { machines } = JSON.parse(readFileSync(new URL("../../../data/machinability/machines.json", import.meta.url), "utf8"));
const byId = (id) => machines.find((m) => m.id === id);

test("typing 770 finds the Tormach 770 variants and nothing else", () => {
  const found = choices(machines, "", "770");
  assert.equal(found.length, 7);
  assert.ok(found.every((m) => m.maker === "Tormach" && m.model.includes("770")));
  assert.deepEqual(choices(machines, "Tormach", "770 mx").map((m) => m.id), ["tormach-770mx", "tormach-770mx-ml", "tormach-770mx-microarc4"]);
  assert.equal(choices(machines, "Haas", "770").length, 0);
  assert.equal(choices(machines, "", "").length, machines.length);
  assert.ok(matches(byId("carbide3d-shapeoko-5-pro-4x4"), "shapeoko 4x4"));
});

test("the makers come once each, in the order of the list", () => {
  const list = makers(machines);
  assert.equal(list[0], "Tormach");
  assert.equal(new Set(list).size, list.length);
  assert.ok(list.includes("Haas") && list.includes("Carbide 3D"));
});

test("the 770MX fills 14 x 7.5 x 13.25 in, shown in mm and inches", () => {
  const m = byId("tormach-770mx");
  assert.equal(travelField(m), "355.6, 190.5, 336.55");
  assert.equal(travelText(m), "355.6 x 190.5 x 336.55 mm (14 x 7.5 x 13.25 in)");
  assert.match(about(m), /^Tormach 770MX \(mill\): .* The maker gives 14 x 7\.5 x 13\.25 in\. Source: .*, read 2026-12-10\.$/);
  assert.match(about(byId("fehlmann-picomax55")), /Note: low confidence/);
});

test("a pick fills the coolant only when the machine data names one (CamCraftLabs#290)", () => {
  const m = byId("tormach-770mx");
  assert.equal(coolantAfterPick(m, "mist"), m.coolant ?? "mist");
  assert.equal(coolantAfterPick({ ...m, coolant: "air", coolant_source: "the maker's page" }, "flood"), "air");
  assert.equal(coolantAfterPick({ ...m, coolant: undefined }, "none"), "none");
  assert.equal(coolantAfterPick(undefined, "flood"), "flood");
  assert.match(about({ ...m, coolant: "none", coolant_source: "the maker's page" }), /Coolant: none \(dry\) \(the maker's page\)\.$/);
  assert.doesNotMatch(about({ ...m, coolant: undefined }), /Coolant/);
  for (const x of machines) if (x.coolant) assert.ok(["flood", "mist", "air", "none"].includes(x.coolant) && x.coolant_source, x.id);
});

test("a box has 12 edges, 4 along each axis, of the box's length", () => {
  const edges = boxEdges([10, 20, 30], [4, 6, 8]);
  assert.equal(edges.length, 12);
  for (const axis of [0, 1, 2]) {
    const along = edges.filter((e) => e.axis === axis);
    assert.equal(along.length, 4);
    for (const e of along) assert.equal(e.b[axis] - e.a[axis], [4, 6, 8][axis]);
  }
  const xs = edges.flatMap((e) => [e.a[0], e.b[0]]);
  assert.deepEqual([Math.min(...xs), Math.max(...xs)], [8, 12]);
});

test("an axis the part is longer on is marked and labelled", () => {
  assert.deepEqual(overAxes([100, 50, 400], [355.6, 190.5, 336.55]), [false, false, true]);
  assert.deepEqual(overAxes([10, 10, 10], [10, 10, 10]), [false, false, false]);
  assert.equal(labelText("envelope", 2, [355.6, 190.5, 336.55], [100, 50, 400]), "Z 336.55 mm, part 400");
  assert.equal(labelText("stock", 0, [80, 50, 40], [70, 40, 30]), "Stock X 80 mm");
});
