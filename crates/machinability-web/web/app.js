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

// Marks one card or one place as chosen and shows its faces in the 3D view.
function choose(item, faces) {
  for (const other of document.querySelectorAll("#findings .chosen")) other.classList.remove("chosen");
  item.classList.add("chosen");
  view?.highlight(faces.length ? faces : null);
}

// The place of one finding of a group: where it is, and what differs from the other places.
function placeText(f) {
  const i = f.what.indexOf(": ");
  const what = i < 0 ? "" : f.what.slice(i + 2);
  const where = f.location?.detail ?? "";
  return where && what ? `${where}: ${what}` : where || what;
}

// One card for each problem (CamCraftLabs#263): findings of one rule with the same measured
// value, limit and reason are one group; its places are a list, collapsed by default.
function renderGroup(g, a) {
  const f = a.report.findings[g.findings[0]];
  const li = el("li", `finding ${g.severity}`);
  li.tabIndex = 0;
  const head = el("div", "head");
  head.append(el("span", "sev", SEVERITY[g.severity] ?? g.severity), el("span", "rule", g.rule_id));
  if (g.count > 1) head.append(el("span", "count", `${g.count} places`));
  li.append(head, el("p", "what", g.count > 1 ? `${g.title}: ${g.count} places` : f.what));
  if (g.count === 1 && f.location?.detail) li.append(el("p", "where", `Where: ${f.location.detail}`));
  li.append(el("p", "why", `Why it matters: ${f.why.text}`));
  if (f.why.measured) li.append(el("p", "measure", `Measured ${f.why.measured}; limit ${f.why.limit ?? "-"}.`));
  if (f.why.source?.document) li.append(el("p", "cite", `Source: ${f.why.source.document}.`));
  for (const s of f.suggestions ?? []) li.append(el("p", "fix", `Fix: ${s.fix} (${s.trade_off})`));
  if (f.no_safe_suggestion) li.append(el("p", "fix", `No safe fix: ${f.no_safe_suggestion}`));
  const facesOf = (i) => a.marks[i]?.faces ?? [];
  const faces = [...new Set(g.findings.flatMap(facesOf))];
  if (faces.length === 0) li.append(el("p", "where", "This finding is about the whole part; it marks no face."));
  if (g.count > 1) {
    const details = el("details", "places");
    details.append(el("summary", "", `${g.count} places (choose one to see only its faces)`));
    const list = el("ol");
    for (const i of g.findings) {
      const p = el("li", "place", placeText(a.report.findings[i]));
      p.tabIndex = 0;
      const one = (e) => {
        e.stopPropagation();
        choose(p, facesOf(i));
      };
      p.addEventListener("click", one);
      p.addEventListener("focus", one);
      list.append(p);
    }
    details.append(list);
    li.append(details);
  }
  const show = () => choose(li, faces);
  li.addEventListener("click", show);
  li.addEventListener("focus", show);
  li.dataset.group = String(g.id);
  li.dataset.places = String(g.count);
  return li;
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
    tr.append(el("td", "", d.rule_id), el("td", "", String(d.problems)), el("td", "", String(d.count)), el("td", "", d.points.toFixed(1)));
    body.append(tr);
  }
  $("deductions").hidden = a.deductions.length === 0;
  const list = $("findings");
  list.replaceChildren(...a.groups.map((g) => renderGroup(g, a)));
  if (a.report.findings.length === 0) list.append(el("li", "none", "No findings. That is not a guarantee: see the notes below."));
  if (view) {
    $("view-section").hidden = false;
    view.setPart(r.faces, a.report.findings, a.marks);
  }
}

// Each run gets a number; a run that a newer file or click replaced does not show its result.
let runs = 0;

function clearResult() {
  $("score").hidden = true;
  $("view-section").hidden = true;
  $("findings").replaceChildren();
}

async function run() {
  if (!reader || !current) return;
  const mine = ++runs;
  const file = current;
  const status = $("status");
  let opts;
  try {
    opts = options();
  } catch (e) {
    status.textContent = e.message;
    return;
  }
  status.textContent = `Reading and checking ${file.name}...`;
  // Let the page paint the message before the work starts.
  await new Promise((resolve) => setTimeout(resolve, 20));
  if (mine !== runs) return;
  const t0 = performance.now();
  const r = await reader.analyze(file.name, file.bytes, opts);
  if (mine !== runs) return;
  if (!r.ok) {
    status.textContent = `Cannot check ${file.name}: ${r.error}`;
    clearResult();
    return;
  }
  status.textContent = `${file.name}: ${r.analysis.summary} (checked in ${((performance.now() - t0) / 1000).toFixed(1)} s).`;
  showResult(r);
}

// A STEP file by its name, the same extensions as the file input accepts.
const isStep = (name) => /\.(step|stp)$/i.test(name);

// A new file replaces the last one and is checked at once. A file that is not STEP gets a message.
let picks = 0;
async function useFile(file, how) {
  const mine = ++picks;
  if (!file) {
    $("status").textContent = `That was not a file. ${how} a STEP file (.step or .stp).`;
    return;
  }
  if (!isStep(file.name)) {
    runs += 1; // a run still going for an earlier file must not cover this message
    current = null;
    $("again").disabled = true;
    clearResult();
    $("status").textContent = `${file.name} is not a STEP file. ${how} a file that ends in .step or .stp.`;
    return;
  }
  const bytes = new Uint8Array(await file.arrayBuffer());
  if (mine !== picks) return; // a newer file came while this one was read
  current = { name: file.name, bytes };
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

$("file").addEventListener("change", (e) => {
  const file = e.target.files[0];
  // Empty the input, so that choosing the same file again fires "change" and checks it again.
  e.target.value = "";
  useFile(file, "Choose");
});
$("again").addEventListener("click", run);

// Drag and drop on the whole page (CamCraftLabs#260). The window takes every drag that carries
// files, so a file dropped anywhere is checked and the browser does not open it. "dragenter" and
// "dragleave" also fire for each child element under the pointer, so a count says when the drag
// has left the page.
const hasFiles = (e) => [...(e.dataTransfer?.types ?? [])].includes("Files");
let depth = 0;
function dragging(on) {
  document.body.classList.toggle("dragging", on);
  $("drop").classList.toggle("over", on);
  if (!on) depth = 0;
}
window.addEventListener("dragenter", (e) => {
  if (!hasFiles(e)) return;
  e.preventDefault();
  depth += 1;
  dragging(true);
});
window.addEventListener("dragover", (e) => {
  if (!hasFiles(e)) return;
  e.preventDefault();
  e.dataTransfer.dropEffect = "copy";
  dragging(true);
});
window.addEventListener("dragleave", (e) => {
  if (!hasFiles(e)) return;
  depth -= 1;
  if (depth <= 0) dragging(false);
});
window.addEventListener("drop", (e) => {
  if (!hasFiles(e)) return;
  e.preventDefault();
  dragging(false);
  useFile(e.dataTransfer.files[0], "Drop");
});

$("example").addEventListener("click", async () => {
  const mine = ++picks;
  const bytes = new Uint8Array(await (await fetch("example.step")).arrayBuffer());
  if (mine !== picks) return;
  current = { name: "example.step", bytes };
  $("again").disabled = false;
  await run();
});

start();
