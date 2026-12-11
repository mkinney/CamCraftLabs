// Tests of files.js (CamCraftLabs#330): the page checks STEP files only, and a SolidCraft design
// gets the one-sentence pointer to the plugin, not an error. Original code; Node 20 or later.
// Usage: node --test crates/machinability-web/web/files.test.mjs

import assert from "node:assert/strict";
import test from "node:test";
import { isDesign, isStep, notChecked, pluginPointer } from "./files.js";

test("a STEP file is a file named .step or .stp, in any case", () => {
  for (const name of ["a.step", "A.STEP", "b.stp", "B.Stp", "x.sc.step"]) assert.equal(isStep(name), true, name);
  for (const name of ["a.sc", "a.step.txt", "step", "a.stpx", "a.solidcraft"]) assert.equal(isStep(name), false, name);
});

test("a design is a file named .sc or .solidcraft", () => {
  for (const name of ["a.sc", "A.SC", "part.solidcraft", "Part.SolidCraft", "x.step.sc"]) assert.equal(isDesign(name), true, name);
  for (const name of ["a.step", "a.stp", "a.scx", "sc", "a.sc.step", "solidcraft", "a.solidcraft.zip"]) assert.equal(isDesign(name), false, name);
});

test("a STEP file is checked: no message", () => {
  assert.equal(notChecked({ name: "part.step" }, "Drop"), null);
  assert.equal(notChecked({ name: "PART.STP" }, "Choose"), null);
});

test("a dropped design gets the one sentence that points to the plugin, not an error", () => {
  for (const name of ["bracket.sc", "Bracket.SC", "bracket.solidcraft"]) {
    const m = notChecked({ name }, "Drop");
    assert.equal(m.design, true, name);
    assert.equal(m.text, pluginPointer(name));
    assert.equal(m.text, `For a SolidCraft design (${name}), use the SolidCraft plugin: it keeps the parameters and can apply fixes as real features.`);
    // One sentence: one full stop, at the end (the dots of the file name are not sentence ends).
    assert.equal(m.text.replaceAll(name, "").match(/\./g).length, 1, m.text);
    assert.ok(m.text.endsWith("."), m.text);
    assert.doesNotMatch(m.text, /cannot|error|not a STEP/i, m.text);
  }
});

test("any other file is named and told which files the page takes", () => {
  assert.deepEqual(notChecked({ name: "notes.txt" }, "Drop"), {
    text: "notes.txt is not a STEP file. Drop a file that ends in .step or .stp.",
    design: false,
  });
  assert.deepEqual(notChecked(undefined, "Choose"), { text: "That was not a file. Choose a STEP file (.step or .stp).", design: false });
});
