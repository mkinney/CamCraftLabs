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
let download = null; // the object URL of the last changed STEP

// "Apply fix" (CamCraftLabs#264): the one rule with a fix so far, and the rule's own default
// radius, 1.3 times the smallest tool radius (src/fixweb.rs, machinability::fix).
const FIX_RULE = "MACH-SHARP-CORNER";
const RADIUS_FACTOR = 1.3;
// Findings of one rule with the same measured value and limit are one problem in many places.
const groupKey = (f) => `${f.rule_id}|${f.why.measured ?? ""}|${f.why.limit ?? ""}`;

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

function renderFinding(f, mark, index, groupSize) {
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
  if (f.rule_id === FIX_RULE) {
    const fixes = el("p", "fixes");
    const button = (text, pick) => {
      const b = el("button", "", text);
      b.type = "button";
      b.addEventListener("click", (e) => {
        e.stopPropagation();
        applyFix(pick);
      });
      fixes.append(b);
    };
    button("Apply fix: round this corner", { findings: [index + 1] });
    if (groupSize > 1) button(`Round all ${groupSize} corners like this`, { like: index + 1 });
    li.append(fixes);
  }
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

// The analysis summary for a part with no findings (CamCraftLabs#261), the same text as the CLI;
// its "see the notes below" links to the notes on what is not checked.
const NOTES = "see the notes below.";
function noFindings(summary) {
  const li = el("li", "none");
  if (!summary.endsWith(NOTES)) {
    li.textContent = summary;
    return li;
  }
  const link = el("a", "", NOTES.slice(0, -1));
  link.href = "#notes";
  li.append(summary.slice(0, -NOTES.length), link, ".");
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
  const groups = {};
  for (const f of a.report.findings) groups[groupKey(f)] = (groups[groupKey(f)] ?? 0) + 1;
  list.replaceChildren(...a.report.findings.map((f, i) => renderFinding(f, a.marks[i], i, groups[groupKey(f)])));
  $("fix").hidden = !a.report.findings.some((f) => f.rule_id === FIX_RULE);
  $("fix-radius").placeholder = `${(RADIUS_FACTOR * Number($("radius").value)).toFixed(2)} (default)`;
  if (a.report.findings.length === 0) list.append(noFindings(a.summary));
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
  $("fix").hidden = true;
  $("fix-result").hidden = true;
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
  const n = r.analysis.report.findings.length;
  status.textContent = `${file.name}: ${n} finding${n === 1 ? "" : "s"} (checked in ${((performance.now() - t0) / 1000).toFixed(1)} s).`;
  showResult(r);
  $("fix-result").hidden = true;
}

// Rounds the corners that `pick` names ({findings: [n]}, {like: n} or {} for all), checks the
// changed part again and offers it as a download. The page goes on with the changed part.
async function applyFix(pick) {
  if (!reader || !current) return;
  const status = $("status");
  let request;
  try {
    request = { rule: FIX_RULE, options: options(), stamp: new Date().toISOString().slice(0, 19), ...pick };
    const radius = $("fix-radius").value.trim();
    if (radius) {
      request.radius = Number(radius);
      if (!Number.isFinite(request.radius)) throw new Error("Corner radius: give a number in mm");
    }
  } catch (e) {
    status.textContent = e.message;
    return;
  }
  // A fix is a run too: a newer file or click replaces it.
  const mine = ++runs;
  const file = current;
  status.textContent = `Rounding corners of ${file.name} and checking it again...`;
  await new Promise((resolve) => setTimeout(resolve, 20));
  if (mine !== runs) return;
  const r = await reader.fix(file.name, file.bytes, request);
  if (mine !== runs) return;
  if (!r.ok) {
    status.textContent = `Cannot apply the fix to ${file.name}: ${r.error}. Nothing was changed.`;
    return;
  }
  const o = r.outcome;
  const name = file.name.replace(/(-fixed)?\.(step|stp)$/i, "") + "-fixed.step";
  current = { name, bytes: new TextEncoder().encode(r.step) };
  if (download) URL.revokeObjectURL(download);
  download = URL.createObjectURL(new Blob([current.bytes], { type: "application/step" }));
  const link = $("fix-download");
  link.href = download;
  link.download = name;
  link.textContent = `Download changed STEP (${name})`;
  const grown = o.volume_after - o.volume_before;
  status.textContent =
    `${name}: ${o.corners} corner${o.corners === 1 ? "" : "s"} rounded with R${Number(o.radius.toFixed(2))}; ` +
    `${o.gone.length} finding${o.gone.length === 1 ? "" : "s"} gone, ${r.analysis.report.findings.length} left.`;
  $("fix-summary").textContent =
    `Checked again: score ${Math.round(o.score_before)} -> ${Math.round(o.score_after)} (${o.verdict_after}). ` +
    `Volume +${grown.toFixed(3)} mm^3 in the mesh (the exact fillets add ${o.volume_expected.toFixed(3)} mm^3).`;
  const lines = [];
  for (const [head, list] of [["Gone", o.gone], ["Still there", o.kept], ["New", o.new]]) {
    for (const l of list) lines.push(el("li", head === "Gone" ? "gone" : "", `${head}: ${l.rule_id} ${l.what}`));
  }
  $("fix-lines").replaceChildren(...lines);
  showResult(r);
  $("fix-result").hidden = false;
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
// The rotary axis and re-clamp settings apply to the 4-axis choice only (CamCraftLabs#261).
const showRotary = () => {
  $("rotary-settings").hidden = $("directions").value !== "4axis";
};
$("directions").addEventListener("change", showRotary);
showRotary();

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

$("fix-all").addEventListener("click", () => applyFix({}));

start();
