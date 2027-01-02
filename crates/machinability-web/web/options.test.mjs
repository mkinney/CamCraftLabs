// Tests of the settings a run reads from the page's controls (CamCraftLabs#97, options.js). No
// browser: each control stands in as {value, checked}. Original code; Node 20 or later.
// Usage: node --test crates/machinability-web/web/options.test.mjs

import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";
import { HARDEN_GROUP, numberOf, offerHardened, readOptions } from "./options.js";
import { OWN } from "./otherways.js";

// The page's form: `values[id]` is a control's value (or {value, checked}); a missing id is a fault.
const form = (values) => (id) => {
  const v = values[id];
  if (v === undefined) throw new Error(`the page has no control "${id}"`);
  return typeof v === "object" ? v : { value: String(v), checked: Boolean(v) };
};
const page = {
  directions: "top",
  rotary: "a",
  reclamp: false,
  radius: "3",
  material: "6061",
  coolant: "flood",
  finish: "standard",
  threads: "",
  stock: "",
  travel: "",
  workholding: "",
  "tool-length": "",
  hardened: false,
  "square-fit": "",
  prototype: false,
  ...Object.fromEntries(OWN.map((word) => [`own-${word}`, false])),
};

test("the controls as they stand give the default settings", () => {
  assert.deepEqual(readOptions(form(page)), {
    directions: "top",
    tool_min_radius: 3,
    material: "6061",
    coolant: "flood",
    finish: "standard",
  });
});

test("the 4-axis choice sends the rotary axis and its re-clamp", () => {
  const four = { ...page, directions: "4axis", rotary: "b", reclamp: true };
  assert.equal(readOptions(form(four)).directions, "4axis-b-reclamp");
  assert.equal(readOptions(form({ ...four, reclamp: false })).directions, "4axis-b");
  assert.equal(readOptions(form({ ...page, directions: "4axis", rotary: "a" })).directions, "4axis-a");
});

test("the hardened box sends hardened only when it is ticked (CamCraftLabs#617)", () => {
  assert.equal(readOptions(form(page)).hardened, undefined);
  assert.equal(readOptions(form({ ...page, hardened: true })).hardened, true);
});

test("the square choice sends yes and no, and nothing when it is not told (CamCraftLabs#1285, CamCraftLabs#1332)", () => {
  assert.equal(readOptions(form(page)).square_fit, undefined);
  assert.equal(readOptions(form({ ...page, "square-fit": "yes" })).square_fit, true);
  assert.equal(readOptions(form({ ...page, "square-fit": "no" })).square_fit, false);
});

test("the machines that are there and a first try are sent only when they are ticked (CamCraftLabs#1296)", () => {
  const o = readOptions(form({ ...page, "own-vise": true, "own-lathe": true, prototype: true }));
  assert.deepEqual([o.own, o.prototype], [["lathe", "vise"], true]);
});

test("the hardened box is offered for steels only, and a greyed tick is not sent (CamCraftLabs#617)", () => {
  const box = { value: "on", checked: true, disabled: false };
  const pick = (label) => {
    const material = { value: "x", selectedOptions: label ? [{ closest: () => ({ label }) }] : [] };
    const get = form({ ...page, material, hardened: box });
    offerHardened(get);
    return [box.disabled, box.checked, readOptions(get).hardened];
  };
  assert.deepEqual(pick("Aluminium"), [true, true, undefined]);
  assert.deepEqual(pick("Stainless"), [true, true, undefined]);
  assert.deepEqual(pick(null), [true, true, undefined]);
  assert.deepEqual(pick("Steel"), [false, true, true], "the tick is kept for the next steel");
});

test("the group that offers the hardened box is the steels that the check takes (ISO group P)", () => {
  const table = JSON.parse(readFileSync(new URL("../../../data/machinability/materials.json", import.meta.url), "utf8"));
  const steels = Object.keys(table.materials).filter((id) => table.materials[id].group === "P");
  assert.ok(steels.length > 0);
  assert.deepEqual([...table.list.find((g) => g.group === HARDEN_GROUP).ids].sort(), steels.sort());
});

test("threads are one per line, trimmed and without empty lines", () => {
  const o = readOptions(form({ ...page, threads: " m6 \nM8\n\n 1/4-20 \n" }));
  assert.deepEqual(o.threads, ["m6", "M8", "1/4-20"]);
});

test("stock and travel are three sizes in mm", () => {
  const o = readOptions(form({ ...page, stock: "80, 50,40", travel: " 300 200 150 " }));
  assert.deepEqual(o.stock, [80, 50, 40]);
  assert.deepEqual(o.travel, [300, 200, 150]);
});

test("a size that is not three numbers says so", () => {
  assert.throws(() => readOptions(form({ ...page, stock: "80, 50" })), /Stock size: give three numbers X, Y, Z in mm/);
  assert.throws(() => readOptions(form({ ...page, travel: "80, 50, x" })), /Machine travel: give three numbers X, Y, Z in mm/);
});

test("the vise and the tool length are numbers in mm", () => {
  const o = readOptions(form({ ...page, workholding: " 25 ", "tool-length": "75" }));
  assert.equal(o.workholding_height, 25);
  assert.equal(o.tool_length, 75);
  assert.throws(() => readOptions(form({ ...page, workholding: "tall" })), /Vise or fixture height: give a number in mm/);
  assert.throws(() => readOptions(form({ ...page, "tool-length": "75mm" })), /Tool length: give a number in mm/);
});

// The browser gives an empty value for a text that is no number (CamCraftLabs#1703).
test("a text that is no number is not an empty field", () => {
  const wrong = { value: "", validity: { badInput: true } };
  const empty = { value: "", validity: { badInput: false } };
  assert.throws(() => readOptions(form({ ...page, workholding: wrong })), /Vise or fixture height: give a number in mm/);
  assert.throws(() => readOptions(form({ ...page, "tool-length": wrong })), /Tool length: give a number in mm/);
  const o = readOptions(form({ ...page, workholding: empty, "tool-length": empty }));
  assert.deepEqual([o.workholding_height, o.tool_length], [undefined, undefined]);
  assert.equal(numberOf({ value: "0", validity: { badInput: false } }, "wrong"), 0);
});
