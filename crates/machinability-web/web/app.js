// The page of machinability web (CamCraftLabs#97). Everything runs here: the STEP file is read in
// the browser and given to the WebAssembly module; nothing is sent anywhere. A part can also come
// from a link (CamCraftLabs#429, link.js), which the browser asks for as a public file. A SolidCraft
// design is made into STEP in the browser first (CamCraftLabs#430, design-file.js).
// Text from the file and the rules is put in the page with textContent only, never as HTML.

import { apart } from "./bidi.js";
import { nearAxes } from "./boxes.js";
import { cleanItem, showNotMeasured } from "./clean.js";
import { INTENT_SET, PLUGIN_TIP, designToStep } from "./design-file.js";
import { drawEnvelope } from "./envelope.js";
import { showFileName } from "./file-name.js";
import { isDesign, notChecked } from "./files.js";
import { applyIntent, readIntent } from "./intent.js";
import { load } from "./glue.js";
import { showHoldWays } from "./holdways.js";
import { RESULT_IDS, createLanguage } from "./language.js";
import { createLinkFlow } from "./link.js";
import { offerHardened, readOptions } from "./options.js";
import { showOtherWays } from "./otherways.js";
import { createDropzone } from "./dropzone.js";
import { createFindings } from "./findings.js";
import { doneCard, fixTextBox, outcomeBox, reveal, showBusy, showRefusal } from "./fixcard.js";
import { FIX_RULE, doneText, hasFixFinding, refusal } from "./fixtext.js";
import { cardWhat, fixPicks, fixTexts } from "./list.js";
import { createFullScreen } from "./fullscreen.js";
import { createPicker }from "./machines.js";
import { createMaterialFind } from "./materials.js";
import { showTable } from "./scoretable.js";
import { createAsker, createRotate } from "./rotate.js";
import { createView } from "./view.js";
import { createViewBar } from "./viewbar.js";

const $ = (id) => document.getElementById(id);

let reader = null;
let view = null;
let full = null; // the full screen of the 3D view (fullscreen.js), null without WebGL
let list = null; // the findings list and its legend (findings.js)
let current = null; // {name, bytes} of the last file (for a design: the STEP made from it)
let download = null; // the object URL of the last changed STEP
let fixes = []; // the hole and radius fixes of the shown result (CamCraftLabs#312)
// The options and findings of the shown result: a fix runs with the settings of its report, not with
// settings changed since (CamCraftLabs#334: "flip the part" after a top-only check found no corner).
let shown = null;

// "Apply fix" (CamCraftLabs#264): the rule's own default radius, 1.3 times the smallest tool
// radius (src/fixweb.rs, machinability::fix).
const RADIUS_FACTOR = 1.3;
const setFile = (file) => showFileName($("file-name"), (current = file)?.name); // {name, bytes} or null, named under the chooser (CamCraftLabs#333)
const rotate = createRotate(document, $("rotate"), createAsker(), () => run()); // the hint how to rotate the part (CamCraftLabs#1642)
// Findings of one rule with the same measured value and limit are one problem in many places.
const groupKey = (f) => `${f.rule_id}|${f.why.measured ?? ""}|${f.why.limit ?? ""}`;

function el(tag, className, text) {
  const e = document.createElement(tag);
  if (className) e.className = className;
  if (text !== undefined && text !== null) e.textContent = text;
  return e;
}

// The "Apply fix" buttons of a card (CamCraftLabs#264), for the one rule that has a fix. `card` is
// a card of list.js (one finding, or the places of a group); findings: all findings of the part.
function fixButtons(card, findings) {
  const texts = fixTexts(card, fixes);
  const picks = fixPicks(card, findings, (a, b) => groupKey(a) === groupKey(b), FIX_RULE);
  // Fixes that only SolidCraft makes, as text: holes, radii (CamCraftLabs#312), corner relief (#1285).
  const more = texts.length ? fixTextBox(texts, picks.length > 0) : null;
  if (!picks.length) return more;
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
  if (more) wrap.append(more);
  return wrap;
}

// A part with no findings (CamCraftLabs#337): "No problems found.", the checks that ran and "Not checked"
// (clean.js). The finding filters, the list's help and the key's lines about findings are hidden.
function showClean(clean) {
  $("legend").hidden = clean;
  $("list-hint").hidden = clean;
  for (const li of document.querySelectorAll("#view-key li[data-findings]")) li.hidden = clean;
}

// opts: the options of the run; its travel and stock are drawn as boxes in the 3D view.
function showResult(r, opts) {
  const a = r.analysis;
  $("score").hidden = false;
  // A part with a face that could not be read has no score and no size; the setups text says why.
  $("score-value").textContent = a.score === null ? "No score" : `Score ${Math.round(a.score)} of 100`;
  $("verdict").textContent = `(${a.verdict})`;
  showOtherWays(document, $("other-ways"), r);
  $("setups").textContent =
    `${apart(a.setups_text)}. ` +
    (a.setup_plan_text ? `Plan: ${apart(a.setup_plan_text)}. ` : "") +
    (a.bbox_size ? `Part size ${a.bbox_size.map((x) => x.toFixed(1)).join(" x ")} mm. ` : "") +
    `Read ${r.reader.faces} faces (${Object.entries(r.reader.kinds).map(([k, n]) => `${n} ${k}`).join(", ")}).` +
    (r.reader.mm_per_unit !== 1 ? ` The file is in ${r.reader.mm_per_unit === 25.4 ? "inches" : "metres"}; shown in mm.` : "");
  showHoldWays(document, $("hold-ways"), a);
  drawEnvelope($("envelope"), a.envelope ?? null);
  $("workspace").hidden = false;
  view?.setPart(r.faces);
  view?.setBoxes({ envelope: opts.travel ?? null, stock: opts.stock ?? null, near: nearAxes(a.envelope) });
  fixes = r.fixes ?? [];
  shown = { options: opts, findings: a.report.findings };
  rotate.show(current, r, opts, (gone) => list.show(a.report.findings, a.marks, r.cards ?? [], cleanItem(document, a.checks ?? [], $("findings").lang || "en"), gone));
  showClean(a.report.findings.length === 0);
  showNotMeasured(document, $("not-measured"), a.not_measured ?? [], $("findings").lang);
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
  rotate.clear();
  full?.leave(); // the view goes away, and the message is on the page
  $("score").hidden = true;
  showHoldWays(document, $("hold-ways"), null);
  showOtherWays(document, $("other-ways"), null);
  drawEnvelope($("envelope"), null);
  $("workspace").hidden = true;
  list.show([], []);
  $("fix").hidden = true;
  $("fix-result").hidden = true;
}

// `note`: what to add to the status line of the result (for a design); `failNote`: the same for a
// check that fails.
async function run(note = "", failNote = "") {
  if (!reader || !current) return;
  const mine = ++runs;
  const file = current;
  const status = $("status");
  const failed = (text) => (status.textContent = failNote ? `${text.replace(/\.$/, "")}. ${failNote}` : text);
  let opts;
  try {
    opts = rotate.options(language.add(readOptions($)));
  } catch (e) {
    failed(e.message);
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
    failed(`Cannot check ${file.name}: ${r.error}`);
    clearResult();
    return;
  }
  status.replaceChildren(`${file.name}: `, language.words(r.analysis.problems), ` (checked in ${((performance.now() - t0) / 1000).toFixed(1)} s).${note}`);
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
  // A design's fix is a STEP file too: the page changes the shape, not the design.
  const name = file.name.replace(/(-fixed)?\.(step|stp|sc|solidcraft)$/i, "") + "-fixed.step";
  setFile({ name, bytes: new TextEncoder().encode(r.step) });
  // The page goes on with the changed part: the address must not open the part before it.
  flow.showAddress(null);
  if (download) URL.revokeObjectURL(download);
  download = URL.createObjectURL(new Blob([current.bytes], { type: "application/step" }));
  const link = $("fix-download");
  link.href = download;
  link.download = name;
  link.textContent = `Download changed STEP (${name})`;
  const grown = o.volume_after - o.volume_before;
  status.textContent = doneText(name, o, r.analysis.report.findings.length);
  $("fix-summary").textContent =
    `Checked again: score ${Math.round(o.score_before)} -> ${Math.round(o.score_after)} (${apart(o.verdict_after)}). ` +
    `Volume +${grown.toFixed(3)} mm^3 in the mesh (the exact fillets add ${o.volume_expected.toFixed(3)} mm^3).`;
  const lines = [];
  for (const [head, list] of [["Gone", o.gone], ["Still there", o.kept], ["New", o.new]]) {
    for (const l of list) lines.push(el("li", head === "Gone" ? "gone" : "", `${head}: ${l.rule_id} ${apart(l.what)}`));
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

// A new file replaces the last one and is checked at once. Any other file gets a message
// (files.js) before it is read: a file over the size limit that limit (CamCraftLabs#379), anything
// else which files to use.
let picks = 0;
async function useFile(file, how, link = null) {
  const mine = ++picks;
  rotate.reset();
  flow.showAddress(link);
  const message = notChecked(file, how);
  if (message) {
    // A file that is not checked clears the last result; "not a file" leaves it.
    if (file) drop(message.text);
    else $("status").textContent = message.text;
    return;
  }
  // The first design waits for the reader's download: the old result goes first.
  if (isDesign(file.name)) drop(`Reading the design ${file.name}...`);
  let bytes = new Uint8Array(await file.arrayBuffer());
  if (mine !== picks) return; // a newer file came while this one was read
  let note = "";
  let failNote = "";
  if (isDesign(file.name)) {
    const r = await designToStep(file.name, bytes, (text) => {
      if (mine === picks) $("status").textContent = text;
    });
    if (mine !== picks) return;
    if (!r.ok) {
      drop(`Cannot read the design ${file.name}: ${r.error.replace(/\.$/, "")}.`);
      return;
    }
    // The machining intent that the design keeps goes into the settings before the check.
    const intent = await readIntent(bytes);
    if (mine !== picks) return;
    note = [applyIntent(intent, $, showRotary), PLUGIN_TIP].filter(Boolean).map((x) => ` ${x}`).join("");
    offerHardened($);
    if (intent.intent) failNote = INTENT_SET;
    bytes = r.step;
  }
  setFile({ name: file.name, bytes });
  $("again").disabled = false;
  await run(note, failNote);
}

// The link wiring (CamCraftLabs#429, link.js): the address that names the linked part, the box, and
// a part from a link checked as if dropped. A newer file or link wins.
const flow = createLinkFlow({ input: $("link"), button: $("link-open") }, {
  pick: () => ++picks,
  fresh: (mine) => mine === picks,
  useFile,
  clear: drop,
  say: (text) => {
    $("status").textContent = text;
  },
  check: notChecked,
});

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
      ? "Ready. Drop a STEP file or a SolidCraft design, or choose one."
      : "Ready. Drop a STEP file or a SolidCraft design, or choose one. This browser has no WebGL, so the 3D view is off.";
  } catch (e) {
    $("status").textContent = `The reader did not load: ${e.message}`;
    return;
  }
  flow.ready();
  await flow.openShared();
}

$("file").addEventListener("change", (e) => {
  const file = e.target.files[0];
  // Empty the input, so that choosing the same file again fires "change" and checks it again.
  e.target.value = "";
  useFile(file, "Choose");
});
$("again").addEventListener("click", () => run());
// Another language checks the part again: the words come from the checker (language.js).
const language = createLanguage({ select: $("language"), note: $("language-note"), results: RESULT_IDS.map($) }, () => localStorage, () => run());
// The rotary axis and re-clamp settings apply to the 4-axis choice only (CamCraftLabs#261).
const showRotary = () => {
  $("rotary-settings").hidden = $("directions").value !== "4axis";
};
$("directions").addEventListener("change", showRotary);
showRotary();
// Type-to-search in the grouped material list (CamCraftLabs#289).
createMaterialFind({ find: $("material-find"), select: $("material"), info: $("material-info") });
// Hardened after machining is for steels only (CamCraftLabs#617); a search can change the material too.
for (const [id, event] of [["material", "change"], ["material-find", "input"]]) $(id).addEventListener(event, () => offerHardened($));
offerHardened($);

// Drag and drop on the whole page (CamCraftLabs#260, dropzone.js): the browser does not open the file.
createDropzone($("drop"), (file) => useFile(file, "Drop"));

// The example buttons: the T-slot test part, and the demo part of CamCraftLabs#267 (every kind of
// finding in one part). Both are STEP files of the build, so that no example needs the large design
// reader (#430); each fetch names its file, so the page scan of test.mjs sees every request.
async function loadExample(name, response) {
  const mine = ++picks;
  rotate.reset();
  flow.showAddress(null);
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
