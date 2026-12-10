// The page of machinability web (CamCraftLabs#97). Everything runs here: the STEP file is read in
// the browser and given to the WebAssembly module; nothing is sent anywhere. Text from the file and
// the rules is put in the page with textContent only, never as HTML.

import { load } from "./glue.js";
import { createView } from "./view.js";

const $ = (id) => document.getElementById(id);
const SEVERITY = { unsafe: "Unsafe", will_fail: "Cannot be made as designed", costly: "Costly", note: "Note" };

let reader = null;
let view = null;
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

// The --directions value of the CLI: 4-axis adds the rotary axis and the re-clamp of its ends.
function directions() {
  const d = $("directions").value;
  if (d !== "4axis") return d;
  return `4axis-${$("rotary").value}${$("reclamp").checked ? "-reclamp" : ""}`;
}

function options() {
  const o = { directions: directions(), tool_min_radius: Number($("radius").value), material: $("material").value };
  const threads = $("threads").value.split("\n").map((x) => x.trim()).filter(Boolean);
  if (threads.length) o.threads = threads;
  const stock = triple("stock", "Stock size");
  const travel = triple("travel", "Machine travel");
  if (stock) o.stock = stock;
  if (travel) o.travel = travel;
  return o;
}

function renderFinding(f, mark, index) {
  const li = el("li", `finding ${f.severity}`);
  li.tabIndex = 0;
  const head = el("div", "head");
  head.append(el("span", "sev", SEVERITY[f.severity] ?? f.severity), el("span", "rule", f.rule_id));
  li.append(head, el("p", "what", f.what));
  if (f.location?.detail) li.append(el("p", "where", `Where: ${f.location.detail}`));
  li.append(el("p", "why", `Why it matters: ${f.why.text}`));
  if (f.why.measured) li.append(el("p", "measure", `Measured ${f.why.measured}; limit ${f.why.limit ?? "-"}.`));
  if (f.why.source?.document) li.append(el("p", "cite", `Source: ${f.why.source.document}.`));
  for (const s of f.suggestions ?? []) li.append(el("p", "fix", `Fix: ${s.fix} (${s.trade_off})`));
  if (f.no_safe_suggestion) li.append(el("p", "fix", `No safe fix: ${f.no_safe_suggestion}`));
  const faces = mark?.faces ?? [];
  if (faces.length === 0) li.append(el("p", "where", "This finding is about the whole part; it marks no face."));
  const show = () => {
    for (const other of document.querySelectorAll("#findings li.chosen")) other.classList.remove("chosen");
    li.classList.add("chosen");
    view?.highlight(faces.length ? faces : null);
  };
  li.addEventListener("click", show);
  li.addEventListener("focus", show);
  li.dataset.index = String(index);
  return li;
}

function showResult(r) {
  const a = r.analysis;
  $("score").hidden = false;
  $("score-value").textContent = `Score ${Math.round(a.score)} of 100`;
  $("verdict").textContent = `(${a.verdict})`;
  $("setups").textContent =
    `${a.setups_text}. ` +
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
  const list = $("findings");
  list.replaceChildren(...a.report.findings.map((f, i) => renderFinding(f, a.marks[i], i)));
  if (a.report.findings.length === 0) list.append(el("li", "none", "No findings. That is not a guarantee: see the notes below."));
  if (view) {
    $("view-section").hidden = false;
    view.setPart(r.faces, a.report.findings, a.marks);
  }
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
    $("view-section").hidden = true;
    $("findings").replaceChildren();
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
const showRotary = () => {
  $("rotary-settings").hidden = $("directions").value !== "4axis";
};
$("directions").addEventListener("change", showRotary);
showRotary();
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
