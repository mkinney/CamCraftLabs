// The page of the post checker (CamCraftLabs#663). Everything runs here: the program is read in
// the browser and given to the WebAssembly module; nothing is sent anywhere. Text from the program
// and the rules is put in the page with textContent only, never as HTML.

import { tooLarge } from "./files.js";
import { load } from "./glue.js";
import { AXES, limitsJson, notGiven, tableNote } from "./limits.js";

const $ = (id) => document.getElementById(id);
// The control that the seeded example is written for.
const EXAMPLE_CONTROL = "tormach-pathpilot";

let checker = null;
// The text of the last file, and what the text box made of it: the box turns a CR into a LF, and
// the check must see the line ends of the file.
let lastFile = null;

function programText() {
  const shown = $("program").value;
  return lastFile && lastFile.shown === shown ? lastFile.text : shown;
}
// Counts the checks and file reads, so that a slow one never writes over a later one.
let turn = 0;

function el(tag, className, text) {
  const e = document.createElement(tag);
  if (className) e.className = className;
  if (text !== undefined && text !== null) e.textContent = text;
  return e;
}

const many = (n, one, more = `${one}s`) => `${n} ${n === 1 ? one : more}`;

// Takes the last result off the page: a result must never stand beside a program it is not for.
function clear(status) {
  turn += 1;
  $("findings").replaceChildren();
  $("coverage").hidden = true;
  $("status").textContent = status;
}

function citation(c) {
  if (c.basis === "fact") return `Source: ${c.source}, page ${c.page}. `;
  if (c.basis === "limits") return `Your machine limits: ${c.source}.`;
  return `Our own rule, not from a manual: ${c.reason}`;
}

function renderFinding(f, rulesUrl) {
  const li = el("li", `finding ${f.severity}`);
  const head = el("div", "head");
  head.append(el("span", "line", `Line ${f.line}`), el("span", "sev", f.severity), el("span", "category", f.category));
  li.append(head, el("p", "message", f.message));
  if (f.block) li.append(el("pre", "block", f.block));
  const cite = el("p", "cite", citation(f.cite));
  li.append(cite);
  if (f.cite.basis === "fact") {
    const a = el("a", "", "The rules of this control");
    a.href = rulesUrl;
    a.rel = "noopener noreferrer";
    a.target = "_blank";
    cite.append(a);
    li.append(el("p", "fact", `The fact: ${f.cite.claim}`));
  }
  return li;
}

// The parts of the program, and the kinds of check, that this result says nothing about.
function gaps(r, limits) {
  const out = [];
  if (r.no_fact.length) {
    out.push(`Not checked for ${r.title}, because we have no cited rule for it: ${r.no_fact.join(", ")}.`);
  }
  const missing = notGiven(limits);
  if (missing.length) out.push(`Not checked, because no machine limit is typed in: ${missing.join(", ")}.`);
  const table = tableNote(limits, r.tool_table, r.title);
  if (table) out.push(table);
  const reasons = new Map();
  for (const s of r.skipped) {
    if (!reasons.has(s.reason)) reasons.set(s.reason, new Set());
    reasons.get(s.reason).add(s.line);
  }
  for (const [reason, lines] of reasons) {
    const list = [...lines];
    out.push(`Not checked: ${reason} (${list.length === 1 ? "line" : "lines"} ${list.join(", ")}).`);
  }
  const rest = r.skipped_total - r.skipped.length;
  if (rest > 0) out.push(`${many(rest, "more place")} in the program not checked, not listed here.`);
  return out;
}

function statusText(r) {
  if (r.blocks === 0) return "There is no program to check.";
  const n = r.errors + r.warnings;
  const holes = r.skipped_total > 0 ? ` ${many(r.skipped_total, "place")} in the program could not be checked: see below.` : "";
  if (n === 0) return `No findings for ${r.title}. That is not a guarantee: check your control's manual.${holes}`;
  const cut = n > r.findings.length ? ` The first ${r.findings.length} are shown, errors before warnings.` : "";
  return `${many(r.errors, "error")} and ${many(r.warnings, "warning")} for ${r.title}.${cut}${holes}`;
}

function show(r, limits) {
  $("status").textContent = statusText(r);
  if (r.blocks === 0) return;
  $("findings").append(...r.findings.map((f) => renderFinding(f, r.rules_url)));
  const c = r.checked;
  $("checked").textContent =
    `Read ${many(r.blocks, "block")}: ${many(c.feed_moves, "feed move")}, ` +
    `${many(c.arcs, "arc")} (${c.arc_radii_compared} with start and end radius compared), ` +
    `${many(c.cycle_blocks, "drill cycle block")}, ${many(c.tool_changes, "tool change")}.`;
  $("gaps").replaceChildren(...gaps(r, limits).map((text) => el("li", "", text)));
  $("coverage").hidden = false;
}

function typedLimits() {
  const value = (id) => $(id).value;
  return limitsJson({
    units: value("units"),
    source: value("source"),
    spindle_max: value("spindle-max"),
    feed_max: value("feed-max"),
    tools: value("tools"),
    ...Object.fromEntries(AXES.map((a) => [a, [value(`${a}-min`), value(`${a}-max`)]])),
  });
}

async function run() {
  if (!checker) return;
  clear("Checking...");
  const mine = turn;
  let limits;
  try {
    limits = typedLimits();
  } catch (e) {
    $("limits").open = true;
    clear(`Cannot check. Machine limits: ${e.message}.`);
    return;
  }
  // Let the page show "Checking..." first: the check of a long program holds the page for seconds.
  await new Promise((done) => setTimeout(done));
  if (mine !== turn) return;
  let r;
  try {
    r = await checker.check($("control").value, limits, programText());
  } catch (e) {
    if (mine === turn) clear(`Cannot check: ${e?.message ?? String(e)}.`);
    return;
  }
  if (mine !== turn) return;
  if (r.ok) show(r, limits);
  else clear(`Cannot check: ${r.error}.`);
}

// A changed control or limit checks the program again; with no program there is nothing to say yet.
function again() {
  if ($("program").value.trim() !== "") run();
}

async function useFile(file) {
  if (!file) return;
  const refused = tooLarge(file);
  if (refused) {
    clear(refused);
    return;
  }
  clear(`Reading ${file.name}...`);
  const mine = turn;
  let text;
  try {
    text = await file.text();
  } catch (e) {
    if (mine === turn) clear(`Cannot read ${file.name}: ${e.message}`);
    return;
  }
  if (mine !== turn) return;
  $("program").value = text;
  lastFile = { text, shown: $("program").value };
  await run();
}

async function start() {
  try {
    checker = await load(await fetch("postcheck_web.wasm"));
    for (const c of checker.controls()) {
      const o = el("option", "", c.title);
      o.value = c.id;
      $("control").append(o);
    }
    $("status").textContent = "Ready. Paste a program or drop a file.";
  } catch (e) {
    $("status").textContent = `The checker did not load: ${e.message}`;
  }
}

$("check").addEventListener("click", run);
$("control").addEventListener("change", again);
$("limits").addEventListener("change", again);
$("program").addEventListener("input", () => clear("The program changed. Press Check."));
$("file").addEventListener("change", (e) => {
  const file = e.target.files[0];
  // Empty the input, so that choosing the same file again (posted anew) fires "change" and checks it.
  e.target.value = "";
  useFile(file);
});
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
  clear("Loading the example...");
  const mine = turn;
  let text;
  try {
    const answer = await fetch("example.nc");
    if (!answer.ok) throw new Error(`HTTP ${answer.status}`);
    text = await answer.text();
  } catch (e) {
    if (mine === turn) clear(`The example did not load: ${e.message}`);
    return;
  }
  if (mine !== turn) return;
  $("program").value = text;
  $("control").value = EXAMPLE_CONTROL;
  await run();
});

start();
