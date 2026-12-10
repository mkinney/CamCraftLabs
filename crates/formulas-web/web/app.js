// The page of formulas web (CamCraftLabs#88). Everything runs here: the numbers are read in the
// browser and given to the WebAssembly module; nothing is sent anywhere. Text is put in the page
// with textContent only, never as HTML. The input fields start empty: the page suggests no value.

import { load } from "./glue.js";

const $ = (id) => document.getElementById(id);

let module = null;
let calcs = [];

function el(tag, className, text) {
  const e = document.createElement(tag);
  if (className) e.className = className;
  if (text !== undefined && text !== null) e.textContent = text;
  return e;
}

function current() {
  return calcs.find((c) => c.id === $("calc").value);
}

function unitOf(q) {
  return $("units").value === "inch" ? q.unit_inch : q.unit;
}

// Changing the formula or the unit system clears the fields, so no value is read in the wrong unit.
function showCalc() {
  const c = current();
  if (!c) return;
  $("relation").textContent = `Relation: ${c.relation ?? "-"}`;
  $("valid").textContent = `Valid for: ${c.valid ?? "-"}`;
  $("source").textContent = `Source: ${c.source ?? "-"}, page ${c.page ?? "-"}.`;
  const box = $("inputs");
  box.replaceChildren();
  for (const q of c.inputs) {
    const id = `in-${q.sym}`;
    const label = el("label", "", `${q.label} (${q.sym}, ${unitOf(q)})`);
    label.htmlFor = id;
    const input = el("input");
    input.id = id;
    input.type = "number";
    input.step = "any";
    input.dataset.sym = q.sym;
    input.addEventListener("keydown", (e) => {
      if (e.key === "Enter") run();
    });
    box.append(label, input);
  }
  $("results").tBodies[0].replaceChildren();
  $("status").textContent = "Enter the values, then Compute.";
}

function format(v) {
  return Number.isInteger(v) ? String(v) : String(Number(v.toPrecision(6)));
}

function run() {
  const c = current();
  const body = $("results").tBodies[0];
  body.replaceChildren();
  if (!module || !c) return;
  const values = { units: $("units").value };
  for (const input of $("inputs").querySelectorAll("input")) {
    if (input.value.trim() === "") continue; // missing: the module names it
    values[input.dataset.sym] = Number(input.value);
  }
  const r = module.compute(c.id, values);
  if (!r.ok) {
    $("status").textContent = `Cannot compute: ${r.error}`;
    return;
  }
  $("status").textContent = c.title;
  for (const x of r.results) {
    const tr = el("tr");
    tr.append(el("th", "", `${x.label} (${x.sym})`), el("td", "value", format(x.value)), el("td", "unit", x.unit));
    body.append(tr);
  }
}

async function start() {
  try {
    module = await load(await fetch("formulas_web.wasm"));
    calcs = module.calculators();
    const select = $("calc");
    for (const c of calcs) {
      const o = el("option", "", c.title);
      o.value = c.id;
      select.append(o);
    }
    showCalc();
  } catch (e) {
    $("status").textContent = `The formulas did not load: ${e.message}`;
  }
}

$("calc").addEventListener("change", showCalc);
$("units").addEventListener("change", showCalc);
$("compute").addEventListener("click", run);

start();
