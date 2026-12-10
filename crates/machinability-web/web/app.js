// The page of machinability web (CamCraftLabs#97). Everything runs here: the STEP file is read in
// the browser and given to the WebAssembly module; nothing is sent anywhere. Text from the file and
// the rules is put in the page with textContent only, never as HTML.

import { load } from "./glue.js";
import { createFindings } from "./findings.js";
import { createView } from "./view.js";

const $ = (id) => document.getElementById(id);

let reader = null;
let view = null;
let list = null; // the findings list and its legend (findings.js)
let current = null; // {name, bytes} of the last file

function el(tag, className, text) {
  const e = document.createElement(tag);
  if (className) e.className = className;
  if (text !== undefined && text !== null) e.textContent = text;
  return e;
}

// "80, 50, 40" -> [80, 50, 40]; empty -> undefined; anything else -> an error.
function triple(id, what) {
  const t = $(id).value.trim();
  if (!t) return undefined;
  const n = t.split(/[,\s]+/).filter(Boolean).map(Number);
  if (n.length !== 3 || n.some((x) => !Number.isFinite(x))) throw new Error(`${what}: give three numbers X, Y, Z in mm`);
  return n;
}

function options() {
  const o = { directions: $("directions").value, tool_min_radius: Number($("radius").value), material: $("material").value };
  const threads = $("threads").value.split("\n").map((x) => x.trim()).filter(Boolean);
  if (threads.length) o.threads = threads;
  const stock = triple("stock", "Stock size");
  const travel = triple("travel", "Machine travel");
  if (stock) o.stock = stock;
  if (travel) o.travel = travel;
  return o;
}

function showResult(r) {
  const a = r.analysis;
  $("score").hidden = false;
  $("score-value").textContent = `Score ${Math.round(a.score)} of 100`;
  $("verdict").textContent = `(${a.verdict})`;
  const dirs = a.setup_directions.join(", ");
  $("setups").textContent =
    `${a.setups} setup${a.setups === 1 ? "" : "s"}${dirs ? ` (from ${dirs})` : ""}. ` +
    `Part size ${a.bbox_size.map((x) => x.toFixed(1)).join(" x ")} mm. ` +
    `Read ${r.reader.faces} faces (${Object.entries(r.reader.kinds).map(([k, n]) => `${n} ${k}`).join(", ")}).` +
    (r.reader.mm_per_unit !== 1 ? ` The file is in ${r.reader.mm_per_unit === 25.4 ? "inches" : "metres"}; shown in mm.` : "");
  const body = $("deductions").tBodies[0];
  body.replaceChildren();
  for (const d of a.deductions) {
    const tr = el("tr");
    tr.append(el("td", "", d.rule_id), el("td", "", String(d.count)), el("td", "", d.points.toFixed(1)));
    body.append(tr);
  }
  $("deductions").hidden = a.deductions.length === 0;
  $("workspace").hidden = false;
  view?.setPart(r.faces);
  list.show(a.report.findings, a.marks);
}

async function run() {
  if (!reader || !current) return;
  const status = $("status");
  let opts;
  try {
    opts = options();
  } catch (e) {
    status.textContent = e.message;
    return;
  }
  status.textContent = `Reading and checking ${current.name}...`;
  // Let the page paint the message before the work starts.
  await new Promise((resolve) => setTimeout(resolve, 20));
  const t0 = performance.now();
  const r = await reader.analyze(current.name, current.bytes, opts);
  if (!r.ok) {
    status.textContent = `Cannot check ${current.name}: ${r.error}`;
    $("score").hidden = true;
    $("workspace").hidden = true;
    list.show([], []);
    return;
  }
  const n = r.analysis.report.findings.length;
  status.textContent = `${current.name}: ${n} finding${n === 1 ? "" : "s"} (checked in ${((performance.now() - t0) / 1000).toFixed(1)} s).`;
  showResult(r);
}

async function useFile(file) {
  if (!file) return;
  current = { name: file.name, bytes: new Uint8Array(await file.arrayBuffer()) };
  $("again").disabled = false;
  await run();
}

async function start() {
  try {
    view = createView($("view"));
  } catch {
    view = null;
  }
  // Without WebGL the list and its filters still work; only the canvas is gone.
  if (!view) $("view").hidden = true;
  list = createFindings({ list: $("findings"), legend: $("legend"), all: $("all"), clear: $("clear") }, view);
  try {
    reader = await load(await fetch("machinability_web.wasm"));
    $("status").textContent = view
      ? "Ready. Drop a STEP file or choose one."
      : "Ready. Drop a STEP file or choose one. This browser has no WebGL, so the 3D view is off.";
  } catch (e) {
    $("status").textContent = `The reader did not load: ${e.message}`;
  }
}

$("file").addEventListener("change", (e) => useFile(e.target.files[0]));
$("again").addEventListener("click", run);
const drop = $("drop");
drop.addEventListener("dragover", (e) => {
  e.preventDefault();
  drop.classList.add("over");
});
drop.addEventListener("dragleave", () => drop.classList.remove("over"));
drop.addEventListener("drop", (e) => {
  e.preventDefault();
  drop.classList.remove("over");
  useFile(e.dataTransfer.files[0]);
});
$("example").addEventListener("click", async () => {
  const bytes = new Uint8Array(await (await fetch("example.step")).arrayBuffer());
  current = { name: "example.step", bytes };
  $("again").disabled = false;
  await run();
});

start();
