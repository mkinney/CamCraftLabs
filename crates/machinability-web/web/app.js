// The page of machinability web (CamCraftLabs#97). Everything runs here: the STEP file is read in
// the browser and given to the WebAssembly module; nothing is sent anywhere. A SolidCraft design is
// made into STEP here first, by SolidCraft's engine as WebAssembly (CamCraftLabs#255, design.js).
// Text from the file and the rules is put in the page with textContent only, never as HTML.

import { nearAxes } from "./boxes.js";
import { isDesign, loadDesignReader } from "./design.js";
import { drawEnvelope } from "./envelope.js";
import { load } from "./glue.js";
import { directionsValue } from "./directions.js";
import { createFindings } from "./findings.js";
import { fixPicks, fixTexts } from "./list.js";
import { createPicker } from "./machines.js";
import { createMaterialFind } from "./materials.js";
import { createView } from "./view.js";
import { createViewBar } from "./viewbar.js";

const $ = (id) => document.getElementById(id);

let reader = null;
let view = null;
let list = null; // the findings list and its legend (findings.js)
let current = null; // {name, bytes} of the last file (for a design: the STEP made from it)
let designs = null; // the design reader (design.js), loaded with the first design
let download = null; // the object URL of the last changed STEP
let fixes = []; // the hole and radius fixes of the shown result (CamCraftLabs#312)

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
const directions = () => directionsValue($("directions").value, $("rotary").value, $("reclamp").checked);

function options() {
  const o = { directions: directions(), tool_min_radius: Number($("radius").value), material: $("material").value, coolant: $("coolant").value, finish: $("finish").value };
  const threads = $("threads").value.split("\n").map((x) => x.trim()).filter(Boolean);
  if (threads.length) o.threads = threads;
  const stock = triple("stock", "Stock size");
  const travel = triple("travel", "Machine travel");
  if (stock) o.stock = stock;
  if (travel) o.travel = travel;
  for (const [id, key, what] of [["workholding", "workholding_height", "Vise or fixture height"], ["tool-length", "tool_length", "Tool length"]]) {
    const t = $(id).value.trim();
    if (!t) continue;
    const x = Number(t);
    if (!Number.isFinite(x)) throw new Error(`${what}: give a number in mm`);
    o[key] = x;
  }
  return o;
}

// The "Apply fix" buttons of a card (CamCraftLabs#264), for the one rule that has a fix. `card` is
// a card of list.js (one finding, or the places of a group); findings: all findings of the part.
function fixButtons(card, findings) {
  const texts = fixTexts(card, fixes);
  if (texts.length) {
    // The hole and radius fixes (CamCraftLabs#312): text, since the page does not change holes
    // or radii in a STEP file; the SolidCraft plugin makes them as undoable edits.
    const box = el("div", "fix-text");
    box.append(el("p", "", "Apply fix in SolidCraft (the Machinability plugin's buttons for this finding):"));
    const ul = el("ul", "fix");
    for (const t of texts) ul.append(el("li", "", t));
    box.append(ul, el("p", "", "The page changes only sharp inside corners itself; change this one in SolidCraft or your CAD."));
    return box;
  }
  if (card.first.rule_id !== FIX_RULE) return null;
  const buttons = el("p", "fixes");
  for (const { text, pick } of fixPicks(card, findings, (a, b) => groupKey(a) === groupKey(b))) {
    const b = el("button", "", text);
    b.type = "button";
    b.addEventListener("click", (e) => {
      e.stopPropagation();
      applyFix(pick);
    });
    buttons.append(b);
  }
  return buttons;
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

// opts: the options of the run; its travel and stock are drawn as boxes in the 3D view.
function showResult(r, opts) {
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
    tr.append(el("td", "", d.rule_id), el("td", "", String(d.problems)), el("td", "", String(d.count)), el("td", "", d.points.toFixed(1)));
    body.append(tr);
  }
  $("deductions").hidden = a.deductions.length === 0;
  drawEnvelope($("envelope"), a.envelope ?? null);
  $("workspace").hidden = false;
  view?.setPart(r.faces);
  view?.setBoxes({ envelope: opts.travel ?? null, stock: opts.stock ?? null, near: nearAxes(a.envelope) });
  fixes = r.fixes ?? [];
  list.show(a.report.findings, a.marks, r.cards ?? [], noFindings(a.summary));
  $("fix").hidden = !a.report.findings.some((f) => f.rule_id === FIX_RULE);
  $("fix-radius").placeholder = `${(RADIUS_FACTOR * Number($("radius").value)).toFixed(2)} (default)`;
}

// Each run gets a number; a run that a newer file or click replaced does not show its result.
let runs = 0;

function clearResult() {
  fixes = [];
  $("score").hidden = true;
  drawEnvelope($("envelope"), null);
  $("workspace").hidden = true;
  list.show([], []);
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
  status.textContent = `${file.name}: ${r.analysis.problems} (checked in ${((performance.now() - t0) / 1000).toFixed(1)} s).`;
  showResult(r, opts);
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
  // A design's fix is a STEP file too: the page changes the shape, not the design.
  const name = file.name.replace(/(-fixed)?\.(step|stp|sc|solidcraft)$/i, "") + "-fixed.step";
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
  showResult(r, request.options);
  $("fix-result").hidden = false;
}

// A STEP file by its name, the same extensions as the file input accepts.
const isStep = (name) => /\.(step|stp)$/i.test(name);

// Stops showing the last result: a file that cannot be checked must not leave it on the page.
function drop(message) {
  runs += 1; // a run still going for an earlier file must not cover this message
  current = null;
  $("again").disabled = true;
  clearResult();
  $("status").textContent = message;
}

// A SolidCraft design to STEP bytes, with the design reader (fetched the first time). Gives
// {ok, step} or {ok: false, error}.
async function designToStep(name, bytes) {
  if (!designs) {
    $("status").textContent = `Loading the SolidCraft design reader for ${name} (a large file, fetched once)...`;
    // "no-cache" as for the page's own module (CamCraftLabs#328): a kept copy is used only when the
    // server says it is unchanged.
    designs = fetch("machinability_sc_bg.wasm", { cache: "no-cache" }).then(loadDesignReader);
  }
  let reader;
  try {
    reader = await designs;
  } catch (e) {
    designs = null; // try again with the next design
    return { ok: false, error: `the design reader did not load (${e.message})` };
  }
  $("status").textContent = `Making ${name} into STEP with SolidCraft...`;
  await new Promise((resolve) => setTimeout(resolve, 20));
  return reader.toStep(bytes);
}

// A new file replaces the last one and is checked at once. A file that is neither STEP nor a
// SolidCraft design gets a message.
let picks = 0;
async function useFile(file, how) {
  const mine = ++picks;
  if (!file) {
    $("status").textContent = `That was not a file. ${how} a STEP file (.step or .stp) or a SolidCraft design (.sc or .solidcraft).`;
    return;
  }
  if (!isStep(file.name) && !isDesign(file.name)) {
    drop(`${file.name} is not a STEP file or a SolidCraft design. ${how} a file that ends in .step, .stp, .sc or .solidcraft.`);
    return;
  }
  let bytes = new Uint8Array(await file.arrayBuffer());
  if (mine !== picks) return; // a newer file came while this one was read
  if (isDesign(file.name)) {
    runs += 1; // an earlier run must not show its result over this design
    const r = await designToStep(file.name, bytes);
    if (mine !== picks) return;
    if (!r.ok) {
      drop(`Cannot read the design ${file.name}: ${r.error}`);
      return;
    }
    bytes = r.step;
  }
  current = { name: file.name, bytes };
  $("again").disabled = false;
  await run();
}

async function start() {
  try {
    view = createView($("view"), {
      labels: $("box-labels"),
      toolbar: $("view-buttons"),
      envelope: $("show-envelope"),
      stock: $("show-stock"),
    });
  } catch {
    view = null;
  }
  // Without WebGL the list and its filters still work; only the view and its buttons are gone.
  if (view) createViewBar($("viewbar"), view);
  else $("stage").hidden = true;
  list = createFindings({ list: $("findings"), legend: $("legend"), all: $("all"), clear: $("clear"), pane: $("pane") }, view, fixButtons);
  try {
    // "no-cache": the browser asks the server each time (an unchanged module answers 304), so a
    // module from an older build is never run under a newer page (CamCraftLabs#328: an old cached
    // checker refused the page's "top").
    reader = await load(await fetch("machinability_web.wasm", { cache: "no-cache" }));
    const m = reader.machines();
    if (m.ok) {
      createPicker({ find: $("machine-find"), maker: $("maker"), machine: $("machine"), info: $("machine-info"), travel: $("travel"), coolant: $("coolant") }, m.machines);
    } else {
      $("machine-info").textContent = `The machine list did not load: ${m.error}`;
    }
    $("status").textContent = view
      ? "Ready. Drop a STEP file or a SolidCraft design, or choose one."
      : "Ready. Drop a STEP file or a SolidCraft design, or choose one. This browser has no WebGL, so the 3D view is off.";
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
// Type-to-search in the grouped material list (CamCraftLabs#289).
createMaterialFind({ find: $("material-find"), select: $("material"), info: $("material-info") });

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
  const bytes = new Uint8Array(await (await fetch("example.step", { cache: "no-cache" })).arrayBuffer());
  if (mine !== picks) return;
  current = { name: "example.step", bytes };
  $("again").disabled = false;
  await run();
});

$("fix-all").addEventListener("click", () => applyFix({}));

start();
