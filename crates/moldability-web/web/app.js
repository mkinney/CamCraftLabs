// The page of moldability web (CamCraftLabs#428). Everything runs here: the STEP or STL file is read
// in the browser and given to the WebAssembly module; nothing is sent anywhere. A part can also come
// from a link (CamCraftLabs#429, link.js), which the browser asks for as a public file. A SolidCraft
// design is made into STEP in the browser first (CamCraftLabs#430, design-file.js). The 3D view, the
// finding cards, the theme, the drop and the link code are the machinability page's own files, put
// beside this one by build.sh. Text from the file and the rules is put in the page with textContent only.

import { speak } from "./bidi.js";
import { cleanItem } from "./clean.js";
import { PLUGIN_TIP, designToStep } from "./design-file.js";
import { createDropzone } from "./dropzone.js";
import { showFileName } from "./file-name.js";
import { isDesign } from "./files.js";
import { createFindings } from "./findings.js";
import { createFullScreen } from "./fullscreen.js";
import { open } from "./glue.js";
import { createLinkFlow, pageAddress } from "./link.js";
import { isStl, notChecked } from "./mold-files.js";
import { materialsOf, options, summaryParts } from "./mold-settings.js";
import { showPour } from "./pour.js";
import { createPresses } from "./presses.js";
import { createView } from "./view.js";
import { createViewBar } from "./viewbar.js";

const $ = (id) => document.getElementById(id);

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
  language: $("language").value,
});

function option(id, name) {
  const o = document.createElement("option");
  o.value = id;
  o.textContent = name;
  return o;
}

// `text` as a piece of a line that is in another language: the checker's words in an English line, or
// the page's own words in a line of the checker (CamCraftLabs#1107).
function words(text, language = $("language").value) {
  const span = speak(document.createElement("span"), language);
  span.textContent = text;
  return span;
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
  const none = speak(option("", "None"), "en");
  $("machine").replaceChildren(none, ...choices.machines.map((m) => option(m.id, m.name)));
  $("machine").value = machine;
  showMaterials();
  // What a screen reader speaks in that language; findings.js marks its own English labels.
  for (const id of ["process", "material", "machine", "findings", "problems"]) speak($(id), $("language").value);
}

async function changeLanguage() {
  const r = await module.call("choices_in", "", { language: $("language").value }, new Uint8Array());
  if (!r.ok) return say(`Cannot change the language: ${r.error}`);
  choices = r;
  showChoices();
  await run();
}

// A part with no findings: the filters and the key's lines about findings have nothing to act on.
function showClean(clean) {
  $("legend").hidden = clean;
  $("list-hint").hidden = clean;
  for (const li of document.querySelectorAll("#view-key li[data-findings]")) li.hidden = clean;
}

function showResult(r, name) {
  const c = r.check;
  const findings = c.report.findings;
  $("summary").hidden = false;
  const problems = findings.length ? c.problems.charAt(0).toLocaleUpperCase($("language").value) + c.problems.slice(1) : words("No findings", "en");
  $("problems").replaceChildren(`${c.rating.text} `, problems);
  $("facts").replaceChildren(...summaryParts(c, r.reader, isStl(name), $("language").value).map((p) => (p.own ? words(p.text) : p.text)));
  $("workspace").hidden = false;
  view?.setPart(r.faces);
  view?.setBoxes({});
  list.show(findings, c.marks, r.cards, cleanItem(document, c.checks));
  showClean(findings.length === 0);
  showPour($("pour"), r.pour, $("language").value);
}

function clearResult() {
  full?.leave(); // the view goes away, and the message is on the page
  $("summary").hidden = true;
  $("workspace").hidden = true;
  showPour($("pour"), null);
  list.show([], []);
}

// `note`: what to add to the status line of the result (for a design).
async function run(note = "") {
  if (!module || !current) return;
  const mine = ++runs;
  const file = current;
  const status = $("status");
  const unused = presses.unused();
  let opts;
  try {
    opts = options(values());
  } catch (e) {
    status.textContent = e.message;
    clearResult(); // the result on the page can be of another file
    return;
  }
  status.textContent = `Reading and checking ${file.name}...`;
  // Let the page paint the message before the work starts.
  await new Promise((resolve) => setTimeout(resolve, 20));
  if (mine !== runs) return;
  const t0 = performance.now();
  const r = await module.call("check", file.name, opts, file.bytes);
  if (mine !== runs) return;
  if (!r.ok) {
    status.textContent = `Cannot check ${file.name}: ${r.error}`;
    clearResult();
    return;
  }
  showResult(r, file.name);
  status.replaceChildren(`${file.name}: `, words(r.check.problems), ` (checked in ${((performance.now() - t0) / 1000).toFixed(1)} s).${unused && ` ${unused}`}${note}`);
}

const say = (text) => {
  $("status").textContent = text;
};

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
  if (design) drop(`Reading the design ${name}...`);
  let bytes;
  try {
    bytes = new Uint8Array(await read());
  } catch (e) {
    if (mine === picks) drop(`Cannot read ${name}: ${e.message}`);
    return;
  }
  if (mine !== picks) return; // a newer file came while this one was read
  if (design) {
    const r = await designToStep(name, bytes, (text) => {
      if (mine === picks) say(text);
    });
    if (mine !== picks) return;
    if (!r.ok) {
      flow.showAddress(null); // the address must not open a part the page is not showing
      drop(`Cannot read the design ${name}: ${r.error.replace(/\.$/, "")}.`);
      return;
    }
    bytes = r.step;
  }
  setFile({ name, bytes });
  $("again").disabled = false;
  await run(design ? ` ${PLUGIN_TIP}` : "");
}

// A new file replaces the last one and is checked at once. A file the page does not read clears the
// last result and gets a message (mold-files.js); "not a file" leaves the result.
async function useFile(file, how, link = null) {
  const message = notChecked(file, how);
  if (!message) return useBytes(file.name, () => file.arrayBuffer(), link);
  if (!file) return say(message.text);
  picks += 1; // a file or design still being read must not cover this message
  flow.showAddress(null);
  drop(message.text);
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
  address: (path, link) => presses.address(pageAddress(path, link)),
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
    $("language").replaceChildren(...choices.languages.map((l) => option(l.id, l.name)));
    for (const o of $("language").options) speak(o, o.value); // each name is in its own language
    showChoices();
    for (const id of ["language", "process", "material", "example", "example-boss"]) $(id).disabled = false;
  } catch (e) {
    say(`The checker did not load: ${e.message}`);
    return;
  }
  const press = presses.open();
  flow.ready();
  // A file dropped while the module was loading wins over the link of the address. A design that is
  // still made into STEP is checked when it is done.
  if (current) return run(isDesign(current.name) ? ` ${PLUGIN_TIP}` : "");
  if (picks) return;
  say(`Ready. Drop a STEP or STL file or a SolidCraft design, or choose one.${view ? "" : " This browser has no WebGL, so the 3D view is off."}${press && ` ${press}`}`);
  await flow.openShared();
}

$("file").addEventListener("change", (e) => {
  const file = e.target.files[0];
  // Empty the input, so that choosing the same file again fires "change" and checks it again.
  e.target.value = "";
  useFile(file, "Choose");
});
$("again").addEventListener("click", () => run());
$("process").addEventListener("change", showMaterials);
$("language").addEventListener("change", changeLanguage);
createDropzone($("drop"), (file) => useFile(file, "Drop"));

// The example buttons: two test parts of data/mold/parts, in the build. Each fetch names its file,
// so the page scan of test.mjs sees every request.
const body = async (response) => {
  if (!response.ok) throw new Error(`the server answered ${response.status}`);
  return response.arrayBuffer();
};
$("example").addEventListener("click", () => useBytes("undercut.step", async () => body(await fetch("undercut.step", { cache: "no-cache" }))));
$("example-boss").addEventListener("click", () => useBytes("boss.step", async () => body(await fetch("boss.step", { cache: "no-cache" }))));

start();
