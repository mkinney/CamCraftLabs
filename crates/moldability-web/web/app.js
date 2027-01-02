// The page of moldability web (CamCraftLabs#428). Everything runs here: the STEP or STL file is read
// in the browser and given to the WebAssembly module; nothing is sent anywhere. A part can also come
// from a link (CamCraftLabs#429, link.js), which the browser asks for as a public file. A SolidCraft
// design is made into STEP in the browser first (CamCraftLabs#430, design-file.js). The 3D view, the
// finding cards, the theme, the drop and the link code are the machinability page's own files, put
// beside this one by build.sh. Text from the file and the rules is put in the page with textContent only.

import { CATALOGS } from "./catalogs.js";
import { cleanItem } from "./clean.js";
import { PLUGIN_TIP, designToStep } from "./design-file.js";
import { createDropzone } from "./dropzone.js";
import { showFileName } from "./file-name.js";
import { isDesign } from "./files.js";
import { createFindings } from "./findings.js";
import { createFullScreen } from "./fullscreen.js";
import { open } from "./glue.js";
import { capital, say as sayIn, sentences, t, told } from "./i18n.js";
import { createLanguage, sharedLanguage, withLanguage } from "./language.js";
import { createLinkFlow, pageAddress } from "./link.js";
import { isStl, notChecked } from "./mold-files.js";
import { materialsOf, options, summaryText } from "./mold-settings.js";
import { readPage } from "./page-text.js";
import { showPour } from "./pour.js";
import { createPresses } from "./presses.js";
import { createView } from "./view.js";
import { createViewBar } from "./viewbar.js";

const $ = (id) => document.getElementById(id);
const say = (message) => sayIn($("status"), message); // a text, or what writes it in the chosen language
// The words of index.html, read before anything changes the page (CamCraftLabs#1676).
const showPage = readPage(document.body, document.querySelector("title"));

let module = null;
let choices = null; // the processes and their materials
let view = null;
let full = null; // the full screen of the 3D view, null without WebGL
let list = null; // the findings list and its legend
let current = null; // {name, bytes} of the last file (for a design: the STEP made from it)
let picks = 0; // each chosen file gets a number; a newer one replaces one still being read
let runs = 0; // each check gets a number; only the newest one shows its result

const setFile = (file) => showFileName($("file-name"), (current = file)?.name);

const values = () => ({
  process: $("process").value,
  material: $("material").value,
  machine: $("machine").value,
  pull: $("pull").value,
  parting: $("parting").value,
  texture: $("texture").value,
  cosmetic: $("cosmetic").value,
  unit: $("unit").value,
  language: language.tag(),
});

function option(id, name) {
  const o = document.createElement("option");
  o.value = id;
  o.textContent = name;
  return o;
}

function showMaterials() {
  const { list: materials, selected } = materialsOf(choices, $("process").value, $("material").value);
  $("material").replaceChildren(...materials.map((m) => option(m.id, m.name)));
  $("material").value = selected;
  // A press takes injection molding only (CamCraftLabs#972).
  $("machine").disabled = $("process").value !== "injection";
}

// The lists of the module in the chosen language, with the same entries selected.
function showChoices() {
  const machine = $("machine").value;
  const process = $("process").value;
  $("process").replaceChildren(...choices.processes.map((p) => option(p.id, p.name)));
  $("process").value = process;
  $("machine").replaceChildren(option("", t("None")), ...choices.machines.map((m) => option(m.id, m.name)));
  $("machine").value = machine;
  showMaterials();
}

// The lists and the findings come from the module: in another language it gives them again. Before it is
// loaded there is nothing to change; start() calls this then.
async function changeLanguage() {
  if (!module) return;
  const r = await module.call("choices_in", "", { language: language.tag() }, new Uint8Array());
  if (!r.ok) return say(() => t("Cannot change the language: {error}", { error: r.error }));
  choices = r;
  showChoices();
  if (asked) await run({ same: true }); // a refused check has no result; the status is in the new language already
}

// A part with no findings: the filters and the key's lines about findings have nothing to act on.
function showClean(clean) {
  $("legend").hidden = clean;
  $("list-hint").hidden = clean;
  for (const li of document.querySelectorAll("#view-key li[data-findings]")) li.hidden = clean;
}

// same: the result on the page in another language, so the chosen finding stays chosen.
function showResult(r, name, same) {
  const c = r.check;
  const findings = c.report.findings;
  $("summary").hidden = false;
  $("problems").textContent = sentences(c.rating.text, findings.length ? capital(c.problems) : t("No findings"));
  $("facts").textContent = summaryText(c, r.reader, isStl(name));
  $("workspace").hidden = false;
  view?.setPart(r.faces);
  view?.setBoxes({});
  list.show(findings, c.marks, r.cards, cleanItem(document, c.checks), [], same);
  showClean(findings.length === 0);
  showPour($("pour"), r.pour);
}

function clearResult() {
  full?.leave(); // the view goes away, and the message is on the page
  $("summary").hidden = true;
  $("workspace").hidden = true;
  showPour($("pour"), null);
  list.show([], []);
}

// What the status adds to the result of a design, until the next "Check again": a function, as the language
// can change.
const NO_NOTE = () => "";
const TIP = () => t(PLUGIN_TIP);
let note = NO_NOTE;
let asked = null; // {file, options, unused} of the last check, null when a wrong setting stopped it

// `same`: the last check again, in another language: with its settings, not with those typed since.
async function run({ same = false } = {}) {
  if (!module || !current) return;
  const mine = ++runs;
  const file = current;
  const again = same && asked?.file === file;
  const unused = again ? asked.unused : presses.unused();
  const tip = note;
  let opts;
  try {
    opts = again ? { ...asked.options, language: language.tag() } : options(values());
  } catch (e) {
    asked = null;
    say(told(e));
    clearResult(); // the result on the page can be of another file
    return;
  }
  asked = { file, options: opts, unused };
  say(() => t("Reading and checking {name}...", { name: file.name }));
  // Let the page paint the message before the work starts.
  await new Promise((resolve) => setTimeout(resolve, 20));
  if (mine !== runs) return;
  const t0 = performance.now();
  const r = await module.call("check", file.name, opts, file.bytes);
  if (mine !== runs) return;
  if (!r.ok) {
    say(() => t("Cannot check {name}: {error}", { name: file.name, error: r.error }));
    clearResult();
    return;
  }
  const seconds = ((performance.now() - t0) / 1000).toFixed(1);
  showResult(r, file.name, again);
  say(() => sentences(t("{name}: {problems} (checked in {seconds} s).", { name: file.name, problems: r.check.problems, seconds }), unused(), tip()));
}

// Stops showing the last result, with a message: a file that cannot be checked must not leave it.
function drop(message) {
  runs += 1; // a run still going for an earlier file must not cover this message
  setFile(null);
  $("again").disabled = true;
  clearResult();
  say(message);
}

// Reads a file that the page takes and checks it: `read()` gives its bytes. `link`: the link that it
// came from, for the page's address. A newer file wins.
async function useBytes(name, read, link = null) {
  const mine = ++picks;
  flow.showAddress(link);
  const design = isDesign(name);
  // The first design waits for the reader's download: the old result goes first.
  if (design) drop(() => t("Reading the design {name}...", { name }));
  let bytes;
  try {
    bytes = new Uint8Array(await read());
  } catch (e) {
    if (mine === picks) drop(() => t("Cannot read {name}: {error}", { name, error: e.message }));
    return;
  }
  if (mine !== picks) return; // a newer file came while this one was read
  if (design) {
    const r = await designToStep(name, bytes, (write) => {
      if (mine === picks) say(write);
    });
    if (mine !== picks) return;
    if (!r.ok) {
      flow.showAddress(null); // the address must not open a part the page is not showing
      drop(() => t("Cannot read the design {name}: {error}.", { name, error: String(r.error).replace(/\.$/, "") }));
      return;
    }
    bytes = r.step;
  }
  setFile({ name, bytes });
  $("again").disabled = false;
  note = design ? TIP : NO_NOTE;
  await run();
}

// A new file replaces the last one and is checked at once. A file the page does not read clears the
// last result and gets a message (mold-files.js); "not a file" leaves the result.
async function useFile(file, how, link = null) {
  const message = notChecked(file, how);
  if (!message) return useBytes(file.name, () => file.arrayBuffer(), link);
  if (!file) return say(() => message.text);
  picks += 1; // a file or design still being read must not cover this message
  flow.showAddress(null);
  drop(() => message.text);
}

// The list of presses (CamCraftLabs#1672). The link flow writes the address anew for each file and link,
// so it asks here for the press in it.
const presses = createPresses({ table: $("press-list"), said: $("press-said"), select: $("machine"), process: $("process") });

// The link wiring (CamCraftLabs#429, link.js): the address that names the linked part, the box, and
// a part from a link checked as if dropped. A newer file or link wins.
const flow = createLinkFlow({ input: $("link"), button: $("link-open") }, {
  pick: () => ++picks,
  fresh: (mine) => mine === picks,
  useFile,
  clear: drop,
  say,
  check: notChecked,
  address: (path, link) => withLanguage(presses.address(pageAddress(path, link)), sharedLanguage(location.search)),
});

async function start() {
  try {
    view = createView($("view"), {});
  } catch {
    view = null; // no WebGL: the list and its filters still work
  }
  if (view) {
    createViewBar($("viewbar"), view);
    full = createFullScreen($("pane"), $("full-screen"), () => view.draw());
  } else {
    $("stage").hidden = true;
    $("view-key").hidden = true;
  }
  list = createFindings({ list: $("findings"), legend: $("legend"), all: $("all"), clear: $("clear"), pane: $("pane-top") }, view);
  try {
    // "no-cache": a module from an older build is never run under a newer page (CamCraftLabs#328).
    const started = await open(await fetch("moldability_web.wasm", { cache: "no-cache" }));
    choices = started.text("choices");
    if (!choices.ok) throw new Error(choices.error);
    module = started;
    await language.ready;
    showChoices();
    if (language.tag() !== "en") await changeLanguage();
    for (const id of ["process", "material", "example", "example-boss"]) $(id).disabled = false;
  } catch (e) {
    say(() => t("The checker did not load: {error}", { error: e.message }));
    return;
  }
  const press = presses.open();
  flow.ready();
  // A file dropped while the module was loading wins over the link of the address. A design that is
  // still made into STEP is checked when it is done.
  if (current) return run();
  if (picks) return;
  say(() => sentences(t("Ready. Drop a STEP or STL file or a SolidCraft design, or choose one."), !view && t("This browser has no WebGL, so the 3D view is off."), press()));
  await flow.openShared();
}

$("file").addEventListener("change", (e) => {
  const file = e.target.files[0];
  // Empty the input, so that choosing the same file again fires "change" and checks it again.
  e.target.value = "";
  useFile(file, "Choose");
});
$("again").addEventListener("click", () => {
  note = NO_NOTE;
  run();
});
$("process").addEventListener("change", showMaterials);
createDropzone($("drop"), (file) => useFile(file, "Drop"));

// The example buttons: two test parts of data/mold/parts, in the build. Each fetch names its file,
// so the page scan of test.mjs sees every request.
const body = async (response) => {
  if (!response.ok) throw new Error(`the server answered ${response.status}`);
  return response.arrayBuffer();
};
$("example").addEventListener("click", () => useBytes("undercut.step", async () => body(await fetch("undercut.step", { cache: "no-cache" }))));
$("example-boss").addEventListener("click", () => useBytes("boss.step", async () => body(await fetch("boss.step", { cache: "no-cache" }))));

// The language of the page (CamCraftLabs#1676, language.js).
say(() => t("Loading the checker..."));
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
  changeLanguage,
);

start();
