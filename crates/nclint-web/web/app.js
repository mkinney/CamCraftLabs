// The page of nc-lint web (CamCraftLabs#27). Everything runs here: the program is read in the
// browser and given to the WebAssembly module; nothing is sent anywhere. Text from the program
// and the rules is put in the page with textContent only, never as HTML.

import { tooLarge } from "./files.js";
import { load } from "./glue.js";
import { clearTaper, runTaper, startTaper } from "./taper.js";

const $ = (id) => document.getElementById(id);
// The control the page starts on, and the one the seeded example is written for.
const DEFAULT_CONTROL = "fanuc-0if-mc";
const IMPACT = {
  unsafe: "Unsafe",
  will_fail: "Will fail",
  costly: "Costly",
  note: "Note",
};

let linter = null;
// The text of the last file, and what the text box made of it: the box turns a CR into a LF, and
// the check must see the line ends of the file.
let lastFile = null;

function programText() {
  const shown = $("program").value;
  return lastFile && lastFile.shown === shown ? lastFile.text : shown;
}

function el(tag, className, text) {
  const e = document.createElement(tag);
  if (className) e.className = className;
  if (text !== undefined && text !== null) e.textContent = text;
  return e;
}

function renderFinding(f) {
  const li = el("li", `finding ${f.severity}`);
  const head = el("div", "head");
  head.append(
    el("span", "line", `Line ${f.line}`),
    el("span", "rule", f.rule),
    el("span", "sev", f.severity),
  );
  if (f.impact) head.append(el("span", "impact", IMPACT[f.impact] ?? f.impact));
  li.append(head, el("p", "message", f.message));
  if (f.block) li.append(el("pre", "block", f.block));
  const cite = el("p", "cite");
  cite.append(`Source: ${f.doc}, page ${f.page}. `);
  const a = el("a", "", "The rule and its fact");
  a.href = f.fact_url;
  a.rel = "noopener noreferrer";
  a.target = "_blank";
  cite.append(a);
  li.append(cite, el("p", "fact", f.fact));
  if (f.why) li.append(el("p", "why", `Why it matters: ${f.why}`));
  for (const s of f.suggest ?? []) {
    li.append(el("p", "fix", `Fix: ${s.fix} (${s.trade_off})${s.sure ? "" : " Not sure it suits your job."}`));
  }
  if (f.no_safe_suggestion) li.append(el("p", "fix", `No safe fix: ${f.no_safe_suggestion}`));
  return li;
}

function renderUnchecked(u) {
  const li = el("li", "finding unchecked");
  const head = el("div", "head");
  head.append(el("span", "line", `Line ${u.line}`), el("span", "sev", "not checked"));
  li.append(head, el("p", "message", `Not checked: ${u.reason}`));
  if (u.block) li.append(el("pre", "block", u.block));
  return li;
}

function run() {
  const out = $("findings");
  const status = $("status");
  out.replaceChildren();
  $("unchecked").replaceChildren();
  if (!linter) return;
  const taper = runTaper(linter, $("control").value, programText());
  const r = linter.lint($("control").value, programText());
  if (!r.ok) {
    status.textContent = `Cannot check: ${r.error}`;
    return;
  }
  const n = r.findings.length;
  const holes = r.unchecked.length;
  status.textContent =
    n === 0
      ? `No findings for ${r.title}.${holes ? "" : " That is not a guarantee: check your control's manual."}`
      : `${n} finding${n === 1 ? "" : "s"} for ${r.title}.`;
  if (holes) {
    status.textContent += ` Not checked: ${holes} part${holes === 1 ? "" : "s"} of the program, listed below.`;
  }
  // The line above counts the rules of the control only.
  if (taper) status.textContent += " The taper check below has something to say too.";
  out.append(...r.findings.map(renderFinding));
  $("unchecked").append(...r.unchecked.map(renderUnchecked));
}

async function start() {
  try {
    linter = await load(await fetch("nclint_web.wasm"));
    const select = $("control");
    const controls = linter.controls();
    // The list comes sorted by maker, then title (CamCraftLabs#520): one <optgroup> per maker.
    let group = null;
    for (const c of controls) {
      if (!group || group.label !== c.maker) {
        group = el("optgroup");
        group.label = c.maker;
        select.append(group);
      }
      const o = el("option", "", c.title);
      o.value = c.id;
      group.append(o);
    }
    if (controls.some((c) => c.id === DEFAULT_CONTROL)) select.value = DEFAULT_CONTROL;
    $("count").textContent = `${controls.length} control${controls.length === 1 ? "" : "s"}`;
    startTaper(linter, run);
    $("status").textContent = "Ready. Paste a program or drop a file.";
  } catch (e) {
    $("status").textContent = `The checker did not load: ${e.message}`;
  }
}

async function useFile(file) {
  if (!file) return;
  const refused = tooLarge(file);
  if (refused) {
    // Findings of the program before must not stand under this message.
    $("findings").replaceChildren();
    $("unchecked").replaceChildren();
    clearTaper();
    $("status").textContent = refused;
    return;
  }
  const text = await file.text();
  $("program").value = text;
  lastFile = { text, shown: $("program").value };
  run();
}

$("check").addEventListener("click", run);
$("control").addEventListener("change", run);
$("file").addEventListener("change", (e) => useFile(e.target.files[0]));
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
  $("program").value = await (await fetch("example.nc")).text();
  const select = $("control");
  if ([...select.options].some((o) => o.value === DEFAULT_CONTROL)) select.value = DEFAULT_CONTROL;
  run();
});

start();
