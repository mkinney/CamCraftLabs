// The page of machinability web (CamCraftLabs#97). Everything runs here: the STEP file is read in
// the browser and given to the WebAssembly module; nothing is sent anywhere. A part can also come
// from a link (CamCraftLabs#429, link.js), which the browser asks for as a public file. The page reads STEP
// files only; a SolidCraft design gets a pointer to the SolidCraft plugin (CamCraftLabs#330, files.js).
// Text from the file and the rules is put in the page with textContent only, never as HTML.

import { nearAxes } from "./boxes.js";
import { cleanItem } from "./clean.js";
import { drawEnvelope } from "./envelope.js";
import { showFileName } from "./file-name.js";
import { notChecked } from "./files.js";
import { intentNote, pageSettings, readIntent } from "./intent.js";
import { load } from "./glue.js";
import { createLinkBox, fetchPart, pageAddress, sharedLink } from "./link.js";
import { directionsValue } from "./directions.js";
import { createFindings } from "./findings.js";
import { doneCard, outcomeBox, reveal, showBusy, showRefusal } from "./fixcard.js";
import { FIX_RULE, doneText, hasFixFinding, refusal } from "./fixtext.js";
import { cardWhat, fixPicks, fixTexts } from "./list.js";
import { createFullScreen } from "./fullscreen.js";
import { createPicker }from "./machines.js";
import { createMaterialFind } from "./materials.js";
import { showTable } from "./scoretable.js";
import { createView } from "./view.js";
import { createViewBar } from "./viewbar.js";

const $ = (id) => document.getElementById(id);

let reader = null;
let view = null;
let full = null; // the full screen of the 3D view (fullscreen.js), null without WebGL
let list = null; // the findings list and its legend (findings.js)
let current = null; // {name, bytes} of the last file
let download = null; // the object URL of the last changed STEP
let fixes = []; // the hole and radius fixes of the shown result (CamCraftLabs#312)
// The options and findings of the shown result: a fix runs with the settings of the report it
// was offered on, not with settings changed since (CamCraftLabs#334: "flip the part" chosen
// after a top-only check made the fix find no sharp corner).
let shown = null;

// "Apply fix" (CamCraftLabs#264): the rule's own default radius, 1.3 times the smallest tool
// radius (src/fixweb.rs, machinability::fix).
const RADIUS_FACTOR = 1.3;
const setFile = (file) => showFileName($("file-name"), (current = file)?.name); // {name, bytes} or null, named under the chooser (CamCraftLabs#333)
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
  const picks = fixPicks(card, findings, (a, b) => groupKey(a) === groupKey(b), FIX_RULE);
  if (!picks.length) return null;
  // The buttons, and under them the outcome of the fix (CamCraftLabs#334).
  const wrap = el("div", "fix-card");
  const buttons = el("p", "fixes");
  const box = outcomeBox();
  for (const { text, pick } of picks) {
    const b = el("button", "", text);
    b.type = "button";
    b.addEventListener("click", (e) => {
      e.stopPropagation();
      const li = wrap.closest("li");
      const at = li ? [...li.parentElement.children].indexOf(li) : 0;
      applyFix(pick, { box, title: cardWhat(card), at });
    });
    buttons.append(b);
  }
  wrap.append(buttons, box);
  return wrap;
}

// A part with no findings (CamCraftLabs#337): just "No problems found.", the checks that ran in a
// closed list, and "Not checked" linked to the notes (clean.js). The finding filters, the list's
// help and the key's lines about findings have nothing to act on, so they are hidden.
function showClean(clean) {
  $("legend").hidden = clean;
  $("list-hint").hidden = clean;
  for (const li of document.querySelectorAll("#view-key li[data-findings]")) li.hidden = clean;
}

// opts: the options of the run; its travel and stock are drawn as boxes in the 3D view.
function showResult(r, opts) {
  const a = r.analysis;
  $("score").hidden = false;
  $("score-value").textContent = `Score ${Math.round(a.score)} of 100`;
  $("verdict").textContent = `(${a.verdict})`;
  $("setups").textContent =
    `${a.setups_text}. ` +
    (a.setup_plan_text ? `Plan: ${a.setup_plan_text}. ` : "") +
    `Part size ${a.bbox_size.map((x) => x.toFixed(1)).join(" x ")} mm. ` +
    `Read ${r.reader.faces} faces (${Object.entries(r.reader.kinds).map(([k, n]) => `${n} ${k}`).join(", ")}).` +
    (r.reader.mm_per_unit !== 1 ? ` The file is in ${r.reader.mm_per_unit === 25.4 ? "inches" : "metres"}; shown in mm.` : "");
  drawEnvelope($("envelope"), a.envelope ?? null);
  $("workspace").hidden = false;
  view?.setPart(r.faces);
  view?.setBoxes({ envelope: opts.travel ?? null, stock: opts.stock ?? null, near: nearAxes(a.envelope) });
  fixes = r.fixes ?? [];
  shown = { options: opts, findings: a.report.findings };
  list.show(a.report.findings, a.marks, r.cards ?? [], cleanItem(document, a.checks ?? []));
  showClean(a.report.findings.length === 0);
  showTable($("deductions"), a.deductions, (rule) => list.chooseRule(rule));
  $("fix").hidden = !hasFixFinding(a.report.findings);
  $("fix-all-outcome").hidden = true;
  $("fix-radius").placeholder = `${(RADIUS_FACTOR * opts.tool_min_radius).toFixed(2)} (default)`;
}

// Each run gets a number; a run that a newer file or click replaced does not show its result.
let runs = 0;

function clearResult() {
  fixes = [];
  shown = null;
  full?.leave(); // the view goes away, and the message is on the page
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
// `from` is where the button is (CamCraftLabs#334): {box, title, at} for a card (its outcome box,
// its title and its place in the list), or null for "Round all sharp inside corners". The
// outcome shows there as well as in the Result area.
async function applyFix(pick, from = null) {
  if (!reader || !current || !shown || !hasFixFinding(shown.findings)) return;
  const status = $("status");
  const box = from?.box ?? $("fix-all-outcome");
  let request;
  try {
    request = { rule: FIX_RULE, options: shown.options, stamp: new Date().toISOString().slice(0, 19), ...pick };
    const radius = $("fix-radius").value.trim();
    if (radius) {
      request.radius = Number(radius);
      if (!Number.isFinite(request.radius)) throw new Error("Corner radius: give a number in mm");
    }
  } catch (e) {
    status.textContent = e.message;
    showRefusal(box, { text: e.message, next: "Correct the Corner radius field and press the button again.", retry: null });
    return;
  }
  // A fix is a run too: a newer file or click replaces it.
  const mine = ++runs;
  const file = current;
  status.textContent = `Rounding corners of ${file.name} and checking it again...`;
  showBusy(box, status.textContent);
  await new Promise((resolve) => setTimeout(resolve, 20));
  if (mine !== runs) return;
  const r = await reader.fix(file.name, file.bytes, request);
  if (mine !== runs) return;
  if (!r.ok) {
    const info = refusal(file.name, r);
    status.textContent = info.text;
    // One click to try again with the radius that fits; it stays in the field for the next fix.
    showRefusal(box, info, (radius) => {
      $("fix-radius").value = String(radius);
      applyFix(pick, from);
    });
    return;
  }
  const o = r.outcome;
  const name = file.name.replace(/(-fixed)?\.(step|stp)$/i, "") + "-fixed.step";
  setFile({ name, bytes: new TextEncoder().encode(r.step) });
  if (download) URL.revokeObjectURL(download);
  download = URL.createObjectURL(new Blob([current.bytes], { type: "application/step" }));
  const link = $("fix-download");
  link.href = download;
  link.download = name;
  link.textContent = `Download changed STEP (${name})`;
  const grown = o.volume_after - o.volume_before;
  status.textContent = doneText(name, o, r.analysis.report.findings.length);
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
  if (!from) {
    reveal($("fix-result"));
    return;
  }
  // The card's findings are gone, so the card is too: a "Fixed" card takes its place.
  const done = doneCard(from.title, status.textContent, $("fix-summary").textContent, lines, download, name);
  const ol = $("findings");
  ol.insertBefore(done.li, ol.children[from.at] ?? null);
  reveal(done.box);
}

// Stops showing the last result: a file that cannot be checked must not leave it on the page.
function drop(message) {
  runs += 1; // a run still going for an earlier file must not cover this message
  setFile(null);
  $("again").disabled = true;
  clearResult();
  $("status").textContent = message;
}

// The machining intent a dropped design keeps (CamCraftLabs#396, intent.js) goes into the settings,
// and the status says so after the plugin pointer. A design without one leaves the settings as
// they were and the pointer alone. Only the fields the intent sets change. A material or finish
// this page does not list stays as it was.
async function takeIntent(file, pointer, mine) {
  const r = await readIntent(new Uint8Array(await file.arrayBuffer()));
  if (mine !== picks) return; // a newer file came while this one was read
  if (!r.intent) {
    if (r.error) $("status").textContent = `${pointer} Its machining intent does not read (${r.error}); the settings are as they were.`;
    return;
  }
  const s = pageSettings(r.intent);
  if (s.directions !== undefined) {
    $("directions").value = s.directions;
    showRotary();
  }
  if (s.rotary !== undefined) $("rotary").value = s.rotary;
  if (s.reclamp !== undefined) $("reclamp").checked = s.reclamp;
  if (s.material !== undefined) {
    $("material-find").value = "";
    $("material-find").dispatchEvent(new Event("input"));
  }
  const kept = [];
  for (const [id, value] of [["material", s.material], ["finish", s.finish]]) {
    if (value === undefined) continue;
    const before = $(id).value;
    $(id).value = value;
    if ($(id).value !== value) {
      $(id).value = before;
      kept.push(`this page has no ${id} "${value}", so it stays as it was`);
    }
  }
  if (s.radius !== undefined) $("radius").value = s.radius;
  if (s.stock !== undefined) $("stock").value = s.stock;
  const name = $("material").value === s.material ? $("material").selectedOptions[0].textContent.replace(/ \(default\)$/, "") : s.material;
  const note = kept.length ? ` (${kept.join("; ")})` : "";
  $("status").textContent = `${pointer} ${intentNote(r.intent, name)}${note}`;
}

// A new file replaces the last one and is checked at once. Any other file gets a message
// (files.js) before it is read: a SolidCraft design the pointer to the plugin, a file over the size
// limit that limit (CamCraftLabs#379), anything else which files to use.
let picks = 0;
async function useFile(file, how, link = null) {
  const mine = ++picks;
  showAddress(link);
  const message = notChecked(file, how);
  if (message) {
    // A file that is not checked clears the last result; "not a file" leaves it.
    if (file) drop(message.text);
    else $("status").textContent = message.text;
    if (message.design) await takeIntent(file, message.text, mine);
    return;
  }
  const bytes = new Uint8Array(await file.arrayBuffer());
  if (mine !== picks) return; // a newer file came while this one was read
  setFile({ name: file.name, bytes });
  $("again").disabled = false;
  await run();
}

// The page's address names the linked part being checked (?url=<link>), so that it can be shared; any
// other file takes the link out of it again.
const showAddress = (link) => history.replaceState(null, "", pageAddress(location.pathname, link));

// A part from a link (CamCraftLabs#429), then the same as a dropped file. A newer file or link wins.
async function useLink(link) {
  const mine = ++picks;
  drop(`Getting the file from ${link}...`);
  const r = await fetchPart(link, notChecked);
  if (mine !== picks) return;
  if (r.error) $("status").textContent = r.error;
  else await useFile(r.file, "Link to", link);
}
const linkBox = createLinkBox({ input: $("link"), button: $("link-open") }, useLink);

async function start() {
  try {
    view = createView($("view"), { labels: $("box-labels"), toolbar: $("view-buttons"), envelope: $("show-envelope"), stock: $("show-stock") });
  } catch {
    view = null;
  }
  // Without WebGL the list and its filters still work; only the view, its buttons and the key
  // that tells how to use them are gone.
  if (view) {
    createViewBar($("viewbar"), view);
    full = createFullScreen($("pane"), $("full-screen"), () => view.draw());
  } else {
    $("stage").hidden = true;
    $("view-key").hidden = true;
  }
  list = createFindings({ list: $("findings"), legend: $("legend"), all: $("all"), clear: $("clear"), pane: $("pane-top") }, view, fixButtons);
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
      ? "Ready. Drop a STEP file, or choose one."
      : "Ready. Drop a STEP file, or choose one. This browser has no WebGL, so the 3D view is off.";
  } catch (e) {
    $("status").textContent = `The reader did not load: ${e.message}`;
    return;
  }
  linkBox.ready();
  const link = sharedLink(location.search);
  if (link) {
    $("link").value = link;
    await useLink(link);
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

// The example buttons: the T-slot test part, and the demo part of CamCraftLabs#267 (every kind of
// finding in one part). Both are STEP files of the build (the page reads STEP only, #330); each
// fetch names its file, so the page scan of test.mjs sees every request.
async function loadExample(name, response) {
  const mine = ++picks;
  showAddress(null);
  const bytes = new Uint8Array(await (await response).arrayBuffer());
  if (mine !== picks) return;
  setFile({ name, bytes });
  $("again").disabled = false;
  await run();
}
$("example").addEventListener("click", () => loadExample("example.step", fetch("example.step", { cache: "no-cache" })));
$("example-demo").addEventListener("click", () =>
  loadExample("machinability_demo.step", fetch("machinability_demo.step", { cache: "no-cache" })),
);

$("fix-all").addEventListener("click", () => applyFix({}));

start();
