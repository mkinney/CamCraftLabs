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

function options() {
  const o = { directions: $("directions").value, tool_min_radius: Number($("radius").value), material: $("material").value };
  const threads = $("threads").value.split("\n").map((x) => x.trim()).filter(Boolean);
  if (threads.length) o.threads = threads;
  const stock = triple("stock", "Stock size");
  const travel = triple("travel", "Machine travel");
  if (stock) o.stock = stock;
  if (travel) o.travel = travel;
  return o;
}

// A picture that the analysis drew (our own SVG) as an image. An <img> runs no script and loads
// nothing; the page's policy allows data: images only.
const svgUrl = (svg) => `data:image/svg+xml;charset=utf-8,${encodeURIComponent(svg)}`;

// "<strong>Label:</strong> text" (CamCraftLabs#269: the labels are bold, the text is not).
function labelled(className, label, text) {
  const p = el("p", className);
  p.append(el("strong", "", `${label}:`), ` ${text}`);
  return p;
}

// One source per line. Its web address is a link that opens in a new tab; a book stays text.
function sourceLine(s) {
  const li = el("li", "", s.before);
  if (s.url) {
    let web = false;
    try {
      web = ["https:", "http:"].includes(new URL(s.url).protocol);
    } catch {
      web = false;
    }
    if (web) {
      const a = el("a", "", s.url);
      a.href = s.url;
      a.target = "_blank";
      a.rel = "noopener";
      li.append(a);
    } else li.append(s.url);
  }
  li.append(s.after);
  return li;
}

function picture(className, svg, alt, width, height) {
  const img = el("img", className);
  img.src = svgUrl(svg);
  img.alt = alt;
  img.width = width;
  img.height = height;
  return img;
}

// The card of a finding: the title in bold, the close-up of the part and the sketch of the rule,
// Where, Measured, Why it matters, the fixes with their trade-offs, and the sources last, closed.
function renderFinding(f, mark, card, index) {
  const li = el("li", `finding ${f.severity}`);
  li.tabIndex = 0;
  const head = el("div", "head");
  head.append(el("span", "sev", SEVERITY[f.severity] ?? f.severity), el("span", "rule", f.rule_id));
  const what = el("p", "what title");
  what.append(el("strong", "", card?.title ?? f.what));
  if (card?.rest) what.append(`: ${card.rest}`);
  li.append(head, what);
  const faces = mark?.faces ?? [];
  const pics = el("div", "pics");
  if (card?.closeup) {
    const alt = faces.length ? "Close-up of the part with the faces of this finding highlighted" : "The whole part (this finding marks no face)";
    const img = picture("closeup", card.closeup, alt, 240, 180);
    img.title = "Show this finding in the 3D view";
    img.addEventListener("click", () => $("view-section").scrollIntoView({ block: "nearest" }));
    pics.append(img);
  }
  if (card?.sketch) pics.append(picture("sketch", card.sketch, `Sketch of the problem (${card.title})`, 240, 150));
  if (pics.childElementCount) li.append(pics);
  if (f.location?.detail) li.append(labelled("where", "Where", f.location.detail));
  if (f.why.measured) li.append(labelled("measure", "Measured", `${f.why.measured}; limit ${f.why.limit ?? "-"}`));
  li.append(labelled("why", "Why it matters", f.why.text));
  const fixes = el("div", "fixes");
  if ((f.suggestions ?? []).length) {
    const label = el("p");
    label.append(el("strong", "", "Fix:"));
    const list = el("ul", "fix");
    for (const s of f.suggestions) {
      const item = el("li", "", s.fix);
      item.append(el("span", "trade", `Trade-off: ${s.trade_off}`));
      list.append(item);
    }
    fixes.append(label, list);
  } else if (f.no_safe_suggestion) fixes.append(labelled("", "Fix", `no safe fix: ${f.no_safe_suggestion}`));
  li.append(fixes);
  const sources = card?.sources ?? [];
  if (sources.length) {
    const box = el("details", "sources");
    const summary = el("summary");
    summary.append(el("strong", "", "Sources"), ` (${sources.length})`);
    const list = el("ol");
    list.append(...sources.map(sourceLine));
    box.append(summary, list);
    li.append(box);
  }
  if (faces.length === 0) li.append(el("p", "where", "This finding is about the whole part; it marks no face."));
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

function showResult(r) {
  const a = r.analysis;
  $("score").hidden = false;
  $("score-value").textContent = `Score ${Math.round(a.score)} of 100`;
  $("verdict").textContent = `(${a.verdict})`;
  const dirs = a.setup_directions.join(", ");
  $("setups").textContent =
    `${a.setups} setup${a.setups === 1 ? "" : "s"}${dirs ? ` (from ${dirs})` : ""}. ` +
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
  list.replaceChildren(...a.report.findings.map((f, i) => renderFinding(f, a.marks[i], r.cards?.[i], i)));
  if (a.report.findings.length === 0) list.append(el("li", "none", "No findings. That is not a guarantee: see the notes below."));
  if (view) {
    $("view-section").hidden = false;
    view.setPart(r.faces, a.report.findings, a.marks);
  }
}

async function run() {
  if (!reader || !current) return;
  const status = $("status");
  let opts;
  try {
    opts = options();
  } catch (e) {
    status.textContent = e.message;
    return;
  }
  status.textContent = `Reading and checking ${current.name}...`;
  // Let the page paint the message before the work starts.
  await new Promise((resolve) => setTimeout(resolve, 20));
  const t0 = performance.now();
  const r = await reader.analyze(current.name, current.bytes, opts);
  if (!r.ok) {
    status.textContent = `Cannot check ${current.name}: ${r.error}`;
    $("score").hidden = true;
    $("view-section").hidden = true;
    $("findings").replaceChildren();
    return;
  }
  const n = r.analysis.report.findings.length;
  status.textContent = `${current.name}: ${n} finding${n === 1 ? "" : "s"} (checked in ${((performance.now() - t0) / 1000).toFixed(1)} s).`;
  showResult(r);
}

async function useFile(file) {
  if (!file) return;
  current = { name: file.name, bytes: new Uint8Array(await file.arrayBuffer()) };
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

$("file").addEventListener("change", (e) => useFile(e.target.files[0]));
$("again").addEventListener("click", run);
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
  const bytes = new Uint8Array(await (await fetch("example.step")).arrayBuffer());
  current = { name: "example.step", bytes };
  $("again").disabled = false;
  await run();
});

start();
