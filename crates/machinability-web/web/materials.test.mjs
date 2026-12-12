// Tests of the material search of the page (CamCraftLabs#289), on the real
// data/machinability/materials.json. Node 20 or later, no packages.
// Usage: node --test crates/machinability-web/web/materials.test.mjs

import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";
import { filterGroups, infoText, keepValue, matches } from "./materials.js";

const table = JSON.parse(readFileSync(new URL("../../../data/machinability/materials.json", import.meta.url), "utf8"));
// The list as the page holds it: [{group, materials: [{id, name, also}]}].
const groups = table.list.map((g) => ({ group: g.group, materials: g.ids.map((id) => ({ id, ...table.materials[id] })) }));
const ids = (gs) => gs.flatMap((g) => g.materials.map((m) => m.id));

test("the shop names find what people buy", () => {
  for (const [query, id] of [
    ["crs", "steel-1018"],
    ["cold rolled", "steel-1018"],
    ["cold-rolled", "steel-1018"],
    ["a36", "steel-a36"],
    ["hrs", "steel-a36"],
    ["hot rolled", "steel-a36"],
    ["c93200", "bronze-c932"],
    ["delrin", "acetal"],
    ["pom", "acetal"],
    ["plexiglass", "acrylic"],
    ["pmma", "acrylic"],
    ["uhmw", "hdpe-uhmw"],
    ["leaded", "steel-12l14"],
    ["fr4", "g10-fr4"],
    ["baltic birch", "plywood"],
    ["maple", "hardwood"],
    ["pine", "softwood"],
  ]) {
    const found = ids(filterGroups(groups, query));
    assert.ok(found.includes(id), `${query} -> ${found}`);
  }
});

test("every word must match, case does not matter, and the order stays that of the list", () => {
  assert.deepEqual(ids(filterGroups(groups, "STAINLESS 30")), ["stainless-303", "stainless-304"]);
  assert.equal(filterGroups(groups, "unobtainium").length, 0);
  assert.deepEqual(ids(filterGroups(groups, "")), ids(groups));
  assert.ok(matches({ id: "x", name: "Mild steel", group: "Steel", also: ["CRS"] }, "steel crs"));
});

test("a group with no match is left out, the others keep their order", () => {
  const shown = filterGroups(groups, "steel");
  assert.deepEqual(
    shown.map((g) => g.group),
    ["Steel", "Stainless"],
  );
});

test("the info line names the material that a search chose", () => {
  const oak = filterGroups(groups, "oak");
  const chosen = keepValue(oak, "aluminum-6061");
  assert.equal(chosen, "hardwood");
  assert.equal(infoText(oak, "oak", chosen), "1 material matches. Material: Hardwood (maple, oak).");
  const steel = filterGroups(groups, "steel");
  assert.match(infoText(steel, "steel", "steel-a36"), /^\d+ materials match\. Material: Hot-rolled steel A36\.$/);
  assert.equal(infoText(filterGroups(groups, "unobtainium"), "unobtainium", "aluminum-6061"), "No material matches; the list shows all of them.");
  assert.equal(infoText(groups, "  ", "aluminum-6061"), "");
});

test("the chosen material stays when it is shown, else the first match is taken", () => {
  const steel = filterGroups(groups, "steel");
  assert.equal(keepValue(steel, "steel-1045"), "steel-1045");
  assert.equal(keepValue(steel, "aluminum-6061"), ids(steel)[0]);
  assert.equal(keepValue([], "aluminum-6061"), "");
});
