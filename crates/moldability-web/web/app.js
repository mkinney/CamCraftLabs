// The page of moldability web (CamCraftLabs#428). Everything runs here: the STEP or STL file is read
// in the browser and given to the WebAssembly module; nothing is sent anywhere. A part can also come
// from a link (CamCraftLabs#429, link.js), which the browser asks for as a public file. The 3D view, the
// finding cards, the theme, the drop and the link code are the machinability page's own files, put
// beside this one by build.sh. Text from the file and the rules is put in the page with textContent only.

import { cleanItem } from "./clean.js";
import { createDropzone } from "./dropzone.js";
import { showFileName } from "./file-name.js";
import { createFindings } from "./findings.js";
import { createFullScreen } from "./fullscreen.js";
import { open } from "./glue.js";
import { createLinkBox, fetchPart, pageAddress, sharedLink } from "./link.js";
import { isStl, linkRule, notChecked } from "./mold-files.js";
import { materialsOf, options, summaryText } from "./mold-settings.js";
import { createView } from "./view.js";
import { createViewBar } from "./viewbar.js";

const $ = (id) => document.getElementById(id);

let module = null;
let choices = null; // the processes and their materials
let view = null;
let full = null; // the full screen of the 3D view, null without WebGL
let list = null; // the findings list and its legend
let current = null; // {name, bytes} of the last file
let picks = 0; // each chosen file gets a number; a newer one replaces one still being read
let runs = 0; // each check gets a number; only the newest one shows its result

const setFile = (file) => showFileName($("file-name"), (current = file)?.name);

const values = () => ({
  process: $("process").value,
  material: $("material").value,
  pull: $("pull").value,
  parting: $("parting").value,
  texture: $("texture").value,
  unit: $("unit").value,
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
  $("problems").textContent = findings.length ? c.problems.charAt(0).toUpperCase() + c.problems.slice(1) : "No findings";
  $("facts").textContent = summaryText(c, r.reader, isStl(name));
  $("workspace").hidden = false;
  view?.setPart(r.faces);
  view?.setBoxes({});
  list.show(findings, c.marks, r.cards, cleanItem(document, c.checks));
  showClean(findings.length === 0);
}

function clearResult() {
  full?.leave(); // the view goes away, and the message is on the page
  $("summary").hidden = true;
  $("workspace").hidden = true;
  list.show([], []);
}

async function run() {
  if (!module || !current) return;
  const mine = ++runs;
  const file = current;
  const status = $("status");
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
  status.textContent = `${file.name}: ${r.check.problems} (checked in ${((performance.now() - t0) / 1000).toFixed(1)} s).`;
}

async function useBytes(name, read) {
  const mine = ++picks;
  let bytes;
  try {
    bytes = new Uint8Array(await read());
  } catch (e) {
    if (mine === picks) $("status").textContent = `Cannot read ${name}: ${e.message}`;
    return;
  }
  if (mine !== picks) return; // a newer file came while this one was read
  setFile({ name, bytes });
  $("again").disabled = false;
  await run();
}

// Stops showing the last result, with a message: a file that cannot be checked must not leave it.
function drop(message) {
  picks += 1;
  runs += 1; // a run still going for an earlier file must not cover this message
  setFile(null);
  $("again").disabled = true;
  clearResult();
  $("status").textContent = message;
}

// The page's address names the linked part being checked (?url=<link>), so that it can be shared; any
// other file takes the link out of it again.
const showAddress = (link) => history.replaceState(null, "", pageAddress(location.pathname, link));

// A new file replaces the last one and is checked at once. A file the page does not read clears the
// last result and gets a message (mold-files.js); "not a file" leaves the result. `link`: the link
// the file came from, for the page's address.
async function useFile(file, how, link = null) {
  showAddress(link);
  const message = notChecked(file, how);
  if (!message) return useBytes(file.name, () => file.arrayBuffer());
  if (file) drop(message);
  else $("status").textContent = message;
}

// A part from a link (CamCraftLabs#429), then the same as a dropped file. A newer file or link wins.
async function useLink(link) {
  drop(`Getting the file from ${link}...`);
  const mine = picks;
  const r = await fetchPart(link, linkRule).catch((e) => ({ error: `Cannot get the file: ${e.message}` }));
  if (mine !== picks) return;
  if (r.error) {
    showAddress(null); // the address must not still open an earlier link
    $("status").textContent = r.error;
  } else {
    await useFile(r.file, "Link to", link);
  }
}
const linkBox = createLinkBox({ input: $("link"), button: $("link-open") }, useLink);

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
    $("process").replaceChildren(...choices.processes.map((p) => option(p.id, p.name)));
    showMaterials();
    for (const id of ["process", "material", "example", "example-boss"]) $(id).disabled = false;
    $("status").textContent = `Ready. Drop a STEP or STL file, or choose one.${view ? "" : " This browser has no WebGL, so the 3D view is off."}`;
    if (current) await run(); // a file chosen while the module was loading
  } catch (e) {
    $("status").textContent = `The checker did not load: ${e.message}`;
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
$("process").addEventListener("change", showMaterials);
createDropzone($("drop"), (file) => useFile(file, "Drop"));

// The example buttons: two test parts of data/mold/parts, in the build. Each fetch names its file,
// so the page scan of test.mjs sees every request.
const body = async (response) => {
  if (!response.ok) throw new Error(`the server answered ${response.status}`);
  return response.arrayBuffer();
};
const example = (name, read) => {
  showAddress(null);
  useBytes(name, read);
};
$("example").addEventListener("click", () => example("undercut.step", async () => body(await fetch("undercut.step", { cache: "no-cache" }))));
$("example-boss").addEventListener("click", () => example("boss.step", async () => body(await fetch("boss.step", { cache: "no-cache" }))));

start();
