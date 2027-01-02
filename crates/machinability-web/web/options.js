// The settings of a check, read from the page's controls (CamCraftLabs#97). Original code. The
// fields and their meaning are the checker's own (machinability::settings); `get(id)` gives the
// page's control of that id ({value, checked}), so the rules can be tested without a browser.

import { directionsValue } from "./directions.js";
import { Told, mark } from "./i18n.js";
import { ownWords } from "./otherways.js";

// The list group of the materials that MACH-HARDEN checks: ISO group P, as harden::applies
// (options.test.mjs compares the two with materials.json).
export const HARDEN_GROUP = "Steel";

// Offers the hardened box only while the chosen material is a steel (CamCraftLabs#617). A tick stays
// in the greyed box, so it is there again when the user goes back to a steel.
export function offerHardened(get) {
  const group = get("material").selectedOptions[0]?.closest("optgroup");
  // materials.js keeps the English name of a group: its label is in the language of the page.
  get("hardened").disabled = (group?.dataset?.group ?? group?.label) !== HARDEN_GROUP;
}

// "80, 50, 40" -> [80, 50, 40]; empty -> undefined; anything else -> an error.
function triple(get, id, wrong) {
  const t = get(id).value.trim();
  if (!t) return undefined;
  const n = t.split(/[,\s]+/).filter(Boolean).map(Number);
  if (n.length !== 3 || n.some((x) => !Number.isFinite(x))) throw new Told(wrong);
  return n;
}

// The number of an <input type="number">: undefined when the field is empty. A text that is no number gives an
// empty `value` too, and only `badInput` tells the two apart (CamCraftLabs#1703).
export function numberOf(field, wrong) {
  const typed = field.value.trim();
  const x = Number(typed);
  if (field.validity?.badInput || !Number.isFinite(x)) throw new Told(wrong);
  return typed ? x : undefined;
}

// The --directions value of the CLI: 4-axis adds the rotary axis and the re-clamp of its ends.
const directions = (get) => directionsValue(get("directions").value, get("rotary").value, get("reclamp").checked);

export function readOptions(get) {
  const o = { directions: directions(get), tool_min_radius: Number(get("radius").value), material: get("material").value, coolant: get("coolant").value, finish: get("finish").value };
  if (get("hardened").checked && !get("hardened").disabled) o.hardened = true;
  const square = get("square-fit").value;
  if (square) o.square_fit = square === "yes";
  const own = ownWords(get);
  if (own.length) o.own = own;
  if (get("prototype").checked) o.prototype = true;
  const threads = get("threads").value.split("\n").map((x) => x.trim()).filter(Boolean);
  if (threads.length) o.threads = threads;
  const stock = triple(get, "stock", mark("Stock size: give three numbers X, Y, Z in mm"));
  const travel = triple(get, "travel", mark("Machine travel: give three numbers X, Y, Z in mm"));
  if (stock) o.stock = stock;
  if (travel) o.travel = travel;
  const heights = [
    ["workholding", "workholding_height", mark("Vise or fixture height: give a number in mm")],
    ["tool-length", "tool_length", mark("Tool length: give a number in mm")],
  ];
  for (const [id, key, wrong] of heights) {
    const x = numberOf(get(id), wrong);
    if (x !== undefined) o[key] = x;
  }
  return o;
}
