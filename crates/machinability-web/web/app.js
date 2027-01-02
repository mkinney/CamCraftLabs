// The page of machinability web (CamCraftLabs#97). Everything runs here: the STEP file is read in
// the browser and given to the WebAssembly module; nothing is sent anywhere. A part can also come
// from a link (CamCraftLabs#429, link.js), which the browser asks for as a public file. A SolidCraft
// design is made into STEP in the browser first (CamCraftLabs#430, design-file.js).
// Text from the file and the rules is put in the page with textContent only, never as HTML.

import { nearAxes } from "./boxes.js";
import { CATALOGS } from "./catalogs.js";
import { cleanItem, showNotMeasured } from "./clean.js";
import { INTENT_SET, PLUGIN_TIP, designToStep } from "./design-file.js";
import { drawEnvelope } from "./envelope.js";
import { showFileName } from "./file-name.js";
import { isDesign, kindsText, notChecked } from "./files.js";
import { applyIntent, readIntent } from "./intent.js";
import { load } from "./glue.js";
import { showHoldWays } from "./holdways.js";
import { Told, live, say as sayIn, sentences, t, tn, told } from "./i18n.js";
import { createLanguage, sharedLanguage, withLanguage } from "./language.js";
import { createLinkFlow, pageAddress } from "./link.js";
import { offerHardened, readOptions } from "./options.js";
import { showOtherWays } from "./otherways.js";
import { readPage } from "./page-text.js";
import { createDropzone } from "./dropzone.js";
import { createFindings } from "./findings.js";
import { fixButtons, showBusy, showRefusal } from "./fixcard.js";
import { createFixKept } from "./fixkept.js";
import { FIX_RULE, hasFixFinding } from "./fixtext.js";
import { createFullScreen } from "./fullscreen.js";
import { createPicker } from "./machines.js";
import { createMaterialFind } from "./materials.js";
import { showTable } from "./scoretable.js";
import { createAsker, createRotate } from "./rotate.js";
import { createView } from "./view.js";
import { createViewBar } from "./viewbar.js";

const $ = (id) => document.getElementById(id);
const say = (message) => sayIn($("status"), message); // a text, or what writes it in the chosen language
// The words of index.html, read before anything changes the page (CamCraftLabs#1676).
const showPage = readPage(document.body, document.querySelector("title"));

let reader = null;
let view = null;
let full = null; // the full screen of the 3D view (fullscreen.js), null without WebGL
let list = null; // the findings list and its legend (findings.js)
let current = null; // {name, bytes} of the last file (for a design: the STEP made from it)
let download = null; // the object URL of the last changed STEP
let fixes = []; // the hole and radius fixes of the shown result (CamCraftLabs#312)
// The file, options and findings of the shown result: a fix runs with the settings of its report, not with
// settings changed since (CamCraftLabs#334: "flip the part" after a top-only check found no corner).
let shown = null;
let asked = null; // {file, options} of the last check, for the same one in another language (CamCraftLabs#1676)
let refused = null; // says that the last check stopped at a wrong setting; null after another one or a fix
let fixing = Promise.resolve(); // the fix that runs
const kept = createFixKept($, say, (r, opts) => showResult(r, opts)); // what a fix left on the page

// "Apply fix" (CamCraftLabs#264): the rule's own default radius, 1.3 times the smallest tool
// radius (src/fixweb.rs, machinability::fix).
const RADIUS_FACTOR = 1.3;
const setFile = (file) => showFileName($("file-name"), (current = file)?.name); // {name, bytes} or null, named under the chooser (CamCraftLabs#333)
const rotate = createRotate(document, $("rotate"), createAsker(), () => run()); // the hint how to rotate the part (CamCraftLabs#1642)
// What the status adds to the result of a design, or to a check of it that fails: functions, as the
// language can change. They hold for the part until the next "Check again".
const NO_NOTES = { done: () => "", failed: () => "" };
let notes = NO_NOTES;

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
  $("score-value").textContent = a.score === null ? t("No score") : t("Score {score} of 100", { score: Math.round(a.score) });
  $("verdict").textContent = `(${a.verdict})`;
  showOtherWays(document, $("other-ways"), r);
  const unit = r.reader.mm_per_unit;
  $("setups").textContent = sentences(
    t("{text}.", { text: a.setups_text }),
    a.setup_plan_text && t("Plan: {plan}.", { plan: a.setup_plan_text }),
    a.bbox_size && t("Part size {size} mm.", { size: a.bbox_size.map((x) => x.toFixed(1)).join(" x ") }),
    tn(r.reader.faces, "Read {n} face ({kinds}).", "Read {n} faces ({kinds}).", { kinds: kindsText(r.reader.kinds) }),
    unit !== 1 && (unit === 25.4 ? t("The file is in inches; shown in mm.") : t("The file is in metres; shown in mm.")),
  );
  showHoldWays(document, $("hold-ways"), a);
  drawEnvelope($("envelope"), a.envelope ?? null);
  $("workspace").hidden = false;
  view?.setPart(r.faces);
  view?.setBoxes({ envelope: opts.travel ?? null, stock: opts.stock ?? null, near: nearAxes(a.envelope) });
  fixes = r.fixes ?? [];
  shown = { file: current, options: opts, findings: a.report.findings };
  $("fix-all-outcome").hidden = true;
  rotate.show(current, r, opts, (gone) => list.show(a.report.findings, a.marks, r.cards ?? [], cleanItem(document, a.checks ?? []), gone));
  showClean(a.report.findings.length === 0);
  showNotMeasured(document, $("not-measured"), a.not_measured ?? []);
  showTable($("deductions"), a.deductions, (rule) => list.chooseRule(rule));
  $("fix").hidden = !hasFixFinding(a.report.findings);
  live($("fix-radius"), (field) => {
    field.placeholder = t("{radius} (default)", { radius: (RADIUS_FACTOR * opts.tool_min_radius).toFixed(2) });
  });
}

// Each run gets a number; a run that a newer file or click replaced does not show its result.
let runs = 0;

function clearResult() {
  fixes = [];
  kept.forget();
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

const inLanguage = ({ language: _, ...opts }) => (language.tag() === "en" ? opts : { ...opts, language: language.tag() });

// `same`: the last check again, in another language: with its settings, not with those typed since.
async function run({ same = false } = {}) {
  if (!reader || !current) return;
  const mine = ++runs;
  const file = current;
  const note = notes;
  const failure = (write) => () => (note.failed() ? sentences(t("{text}.", { text: write().replace(/\.$/, "") }), note.failed()) : write());
  if (!same) refused = null;
  const again = same && asked?.file === file;
  let opts;
  try {
    opts = inLanguage(again ? asked.options : rotate.options(readOptions($)));
  } catch (e) {
    say((refused = failure(told(e))));
    rotate.stay();
    if (shown?.file !== file) clearResult(); // the result on the page is of another file
    asked = shown && { file, options: shown.options }; // what stands on the page, for another language
    return;
  }
  asked = { file, options: opts };
  if (!again) kept.forget();
  say(() => t("Reading and checking {name}...", { name: file.name }));
  // Let the page paint the message before the work starts.
  await new Promise((resolve) => setTimeout(resolve, 20));
  if (mine !== runs) return;
  const t0 = performance.now();
  const r = await reader.analyze(file.name, file.bytes, opts);
  if (mine !== runs) return;
  if (!r.ok) {
    say(failure(() => t("Cannot check {name}: {error}", { name: file.name, error: r.error })));
    clearResult();
    return;
  }
  const seconds = ((performance.now() - t0) / 1000).toFixed(1);
  say(refused ?? (() => sentences(t("{name}: {problems} (checked in {seconds} s).", { name: file.name, problems: r.analysis.problems, seconds }), note.done())));
  showResult(r, opts);
  $("fix-result").hidden = true;
}

// Rounds the corners that `pick` names ({findings: [n]}, {like: n} or {} for all), checks the
// changed part again and offers it as a download. The page goes on with the changed part.
// `from` is where the button is (CamCraftLabs#334): {box, card, at} for a card (its outcome box,
// the card and its place in the list), or null for "Round all sharp inside corners". The
// outcome shows there as well as in the Result area.
const applyFix = (pick, from) => (fixing = makeFix(pick, from));
async function makeFix(pick, from = null) {
  if (!reader || !current || !shown || !hasFixFinding(shown.findings)) return;
  const box = from?.box ?? $("fix-all-outcome");
  let request;
  try {
    request = { rule: FIX_RULE, options: inLanguage(shown.options), stamp: new Date().toISOString().slice(0, 19), ...pick };
    const radius = $("fix-radius").value.trim();
    if (radius) {
      request.radius = Number(radius);
      if (!Number.isFinite(request.radius)) throw new Told("Corner radius: give a number in mm");
    }
  } catch (e) {
    say(told(e));
    showRefusal(box, { text: e.message, next: t("Correct the Corner radius field and press the button again."), retry: null });
    return;
  }
  // A fix is a run too: a newer file or click replaces it.
  refused = null;
  const mine = ++runs;
  const file = current;
  const busy = () => t("Rounding corners of {name} and checking it again...", { name: file.name });
  say(busy);
  showBusy(box, busy());
  await new Promise((resolve) => setTimeout(resolve, 20));
  if (mine !== runs) return;
  const r = await reader.fix(file.name, file.bytes, request);
  if (mine !== runs) return;
  if (!r.ok) {
    kept.refuse(pick, file.name, r);
    return;
  }
  // A design's fix is a STEP file too: the page changes the shape, not the design.
  const name = file.name.replace(/(-fixed)?\.(step|stp|sc|solidcraft)$/i, "") + "-fixed.step";
  setFile({ name, bytes: new TextEncoder().encode(r.step) });
  // The page goes on with the changed part: the address must not open the part before it.
  flow.showAddress(null);
  if (download) URL.revokeObjectURL(download);
  download = URL.createObjectURL(new Blob([current.bytes], { type: "application/step" }));
  notes = NO_NOTES;
  asked = { file: current, options: request.options };
  kept.done(from, r, { source: file, made: current, request, name, href: download });
}

// The last result in another language. After a fix, the same fix of the same file again, for the checker's
// words: the changed part, its name and its link stay as they are. A refusal is said again over the result.
async function sayAgain() {
  await fixing; // a fix that runs is not lost
  if (refused && !shown) return; // the status is in the new language already
  const fix = kept.of(current);
  if (!fix) return run({ same: true });
  const mine = ++runs;
  const { source, request, name } = fix;
  say(() => t("Reading and checking {name}...", { name }));
  await new Promise((resolve) => setTimeout(resolve, 20));
  if (mine !== runs) return;
  request.options = inLanguage(request.options);
  const r = await reader.fix(source.name, source.bytes, request);
  if (mine !== runs) return;
  if (r.ok) kept.show(r);
  if (r.ok && refused) say(refused);
  if (!r.ok) say(() => t("Cannot check {name}: {error}", { name, error: r.error }));
}

// Stops showing the last result: a file that cannot be checked must not leave it on the page.
function drop(message) {
  runs += 1; // a run still going for an earlier file must not cover this message
  setFile(null);
  $("again").disabled = true;
  clearResult();
  say(message);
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
    if (file) drop(() => message.text);
    else say(() => message.text);
    return;
  }
  // The first design waits for the reader's download: the old result goes first.
  if (isDesign(file.name)) drop(() => t("Reading the design {name}...", { name: file.name }));
  let bytes = new Uint8Array(await file.arrayBuffer());
  if (mine !== picks) return; // a newer file came while this one was read
  notes = NO_NOTES;
  if (isDesign(file.name)) {
    const r = await designToStep(file.name, bytes, (write) => {
      if (mine === picks) say(write);
    });
    if (mine !== picks) return;
    if (!r.ok) {
      drop(() => t("Cannot read the design {name}: {error}.", { name: file.name, error: String(r.error).replace(/\.$/, "") }));
      return;
    }
    // The machining intent that the design keeps goes into the settings before the check.
    const intent = await readIntent(bytes);
    if (mine !== picks) return;
    const taken = applyIntent(intent, $, showRotary);
    notes = { done: () => sentences(taken(), t(PLUGIN_TIP)), failed: () => (intent.intent ? t(INTENT_SET) : "") };
    offerHardened($);
    bytes = r.step;
  }
  setFile({ name: file.name, bytes });
  $("again").disabled = false;
  await run();
}

// The link wiring (CamCraftLabs#429, link.js): the address that names the linked part, the box, and
// a part from a link checked as if dropped. A newer file or link wins.
const flow = createLinkFlow({ input: $("link"), button: $("link-open") }, {
  pick: () => ++picks,
  fresh: (mine) => mine === picks,
  useFile,
  clear: drop,
  say,
  check: notChecked,
  // The address keeps the language that it has (CamCraftLabs#1676).
  address: (path, link) => withLanguage(pageAddress(path, link), sharedLanguage(location.search)),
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
  list = createFindings({ list: $("findings"), legend: $("legend"), all: $("all"), clear: $("clear"), pane: $("pane-top") }, view, (card, findings) => fixButtons(card, findings, fixes, applyFix), kept.written);
  try {
    // "no-cache": the browser asks the server each time (an unchanged module answers 304), so a
    // module from an older build is never run under a newer page (CamCraftLabs#328: an old cached
    // checker refused the page's "top").
    reader = await load(await fetch("machinability_web.wasm", { cache: "no-cache" }));
    const m = reader.machines();
    if (m.ok) {
      createPicker({ find: $("machine-find"), maker: $("maker"), machine: $("machine"), note: $("machine-info"), travel: $("travel"), coolant: $("coolant") }, m.machines);
    } else {
      sayIn($("machine-info"), () => t("The machine list did not load: {error}", { error: m.error }));
    }
    say(() => sentences(t("Ready. Drop a STEP file or a SolidCraft design, or choose one."), !view && t("This browser has no WebGL, so the 3D view is off.")));
  } catch (e) {
    say(() => t("The reader did not load: {error}", { error: e.message }));
    return;
  }
  await language.ready; // a part of the address is checked once, in the chosen language
  flow.ready();
  await flow.openShared();
}

$("file").addEventListener("change", (e) => {
  const file = e.target.files[0];
  // Empty the input, so that choosing the same file again fires "change" and checks it again.
  e.target.value = "";
  useFile(file, "Choose");
});
$("again").addEventListener("click", () => {
  notes = NO_NOTES;
  run();
});
// The rotary axis and re-clamp settings apply to the 4-axis choice only (CamCraftLabs#261).
const showRotary = () => {
  $("rotary-settings").hidden = $("directions").value !== "4axis";
};
$("directions").addEventListener("change", showRotary);
showRotary();
// Type-to-search in the grouped material list (CamCraftLabs#289).
createMaterialFind({ find: $("material-find"), select: $("material"), note: $("material-info") });
// The language of the page (CamCraftLabs#1676, language.js). Another one checks the part again, as the
// findings come from the checker. After the material list, which reads its names in English.
say(() => t("Loading the reader..."));
const language = createLanguage(
  { select: $("language"), note: $("language-note"), root: document.documentElement },
  CATALOGS,
  {
    search: () => location.search,
    languages: navigator.languages,
    storage: () => localStorage,
    keep: (tag) => history.replaceState(null, "", withLanguage(location.pathname + location.search, tag) + location.hash),
  },
  showPage,
  sayAgain,
);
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
  notes = NO_NOTES;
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
