// Tests of files.js (CamCraftLabs#330, CamCraftLabs#430): the page takes STEP files and SolidCraft
// designs, both up to the size limit, and names the rest. Original code; Node 20 or later.
// Usage: node --test crates/machinability-web/web/files.test.mjs

import assert from "node:assert/strict";
import test from "node:test";
import { ACCEPT, MAX_FILE_MB, isDesign, isStep, notChecked } from "./files.js";

test("a STEP file is a file named .step or .stp, in any case", () => {
  for (const name of ["a.step", "A.STEP", "b.stp", "B.Stp", "x.sc.step"]) assert.equal(isStep(name), true, name);
  for (const name of ["a.sc", "a.step.txt", "step", "a.stpx", "a.solidcraft"]) assert.equal(isStep(name), false, name);
});

test("a design is a file named .sc or .solidcraft", () => {
  for (const name of ["a.sc", "A.SC", "part.solidcraft", "Part.SolidCraft", "x.step.sc"]) assert.equal(isDesign(name), true, name);
  for (const name of ["a.step", "a.stp", "a.scx", "sc", "a.sc.step", "solidcraft", "a.solidcraft.zip"]) assert.equal(isDesign(name), false, name);
});

test("a STEP file and a design are checked: no message", () => {
  for (const name of ["part.step", "PART.STP", "bracket.sc", "Bracket.SC", "bracket.solidcraft"]) {
    assert.equal(notChecked({ name }, "Drop"), null, name);
  }
  // Every extension that the file input offers is taken.
  for (const end of ACCEPT.split(",")) assert.equal(notChecked({ name: `a${end}` }, "Choose"), null, end);
});

// CamCraftLabs#379: the size is looked at before any byte is read. These files have no bytes to give:
// reading one throws.
test("a file over 64 MB is refused by its size, a design too; one of exactly 64 MB is taken", () => {
  const file = (name, size) => ({
    name,
    size,
    arrayBuffer: () => assert.fail(`${name} was read`),
  });
  const cap = 64 * 1024 * 1024;
  assert.equal(MAX_FILE_MB, 64);
  for (const name of ["part.step", "a.sc", "b.solidcraft"]) {
    assert.equal(notChecked(file(name, cap), "Drop"), null, name);
    for (const size of [cap + 1, 8 * 1024 ** 3]) {
      assert.deepEqual(notChecked(file(name, size), "Drop"), { text: `${name} is larger than 64 MB, the most this page reads. It was not read.` });
    }
  }
});

test("any other file is named and told which files the page takes", () => {
  assert.deepEqual(notChecked({ name: "notes.txt" }, "Drop"), {
    text: "notes.txt is not a STEP file or a SolidCraft design. Drop a file that ends in .step, .stp, .sc or .solidcraft.",
  });
  assert.deepEqual(notChecked(undefined, "Choose"), {
    text: "That was not a file. Choose a STEP file (.step or .stp) or a SolidCraft design (.sc or .solidcraft).",
  });
});
