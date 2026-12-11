// Every label of the rule sketches fits (CamCraftLabs#297): open each data/machinability/pictures/*.svg
// in headless Chrome and check that the box of each <text> (getBBox(), mapped to the viewBox by its
// CTM) lies inside the viewBox and overlaps no other label, so that a clipped label fails the build.
// Before the pictures it checks itself on two bad sketches (one label past the edge, two labels on
// top of each other) and fails if it does not catch both. Original code; no npm packages: Node 22+.
//
//   node crates/machinability-web/web/svg-labels.mjs [pictures dir] [--chrome <path>]

import assert from "node:assert/strict";
import { readdir } from "node:fs/promises";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { close, connect, findChrome, launch, sleep } from "./chrome.mjs";

// Run in the SVG document: the viewBox and the box of each label in viewBox units.
const MEASURE = `(() => {
  const svg = document.documentElement;
  const vb = svg.viewBox.baseVal;
  const root = svg.getCTM ? svg.getCTM() : null;
  const labels = [...svg.querySelectorAll("text")].map((t) => {
    const b = t.getBBox();
    let m = t.getCTM();
    if (root) m = root.inverse().multiply(m);
    const pts = [[b.x, b.y], [b.x + b.width, b.y], [b.x, b.y + b.height], [b.x + b.width, b.y + b.height]]
      .map(([x, y]) => new DOMPoint(x, y).matrixTransform(m));
    const xs = pts.map((p) => p.x);
    const ys = pts.map((p) => p.y);
    return { text: t.textContent.trim(), x0: Math.min(...xs), y0: Math.min(...ys), x1: Math.max(...xs), y1: Math.max(...ys) };
  });
  return { root: svg.localName, viewBox: vb ? [vb.x, vb.y, vb.width, vb.height] : null, labels };
})()`;

const r1 = (v) => Math.round(v * 10) / 10;
const show = (l) => `"${l.text}" [${r1(l.x0)}, ${r1(l.y0)} .. ${r1(l.x1)}, ${r1(l.y1)}]`;

// The faults of one measured sketch: labels past the viewBox and pairs of labels that overlap.
export function faults(m) {
  const out = [];
  if (m.root !== "svg" || !m.viewBox || !(m.viewBox[2] > 0 && m.viewBox[3] > 0)) return ["no svg root with a viewBox"];
  const [vx, vy, vw, vh] = m.viewBox;
  for (const l of m.labels) {
    if (l.x0 < vx || l.y0 < vy || l.x1 > vx + vw || l.y1 > vy + vh)
      out.push(`${show(l)} runs past the viewBox ${m.viewBox.join(" ")}`);
  }
  for (let i = 0; i < m.labels.length; i += 1)
    for (let j = i + 1; j < m.labels.length; j += 1) {
      const a = m.labels[i];
      const b = m.labels[j];
      if (a.x0 < b.x1 && b.x0 < a.x1 && a.y0 < b.y1 && b.y0 < a.y1) out.push(`${show(a)} overlaps ${show(b)}`);
    }
  return out;
}

// The two bad sketches of the self-check, as data: URLs.
const BAD = {
  clipped: `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 240 150"><text x="130" y="124" font-family="sans-serif" font-size="11">the tool cannot get here</text></svg>`,
  overlapping: `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 240 150"><text x="20" y="40" font-family="sans-serif" font-size="11">first label</text><text x="40" y="44" font-family="sans-serif" font-size="11">second label</text></svg>`,
};
const dataUrl = (svg) => `data:image/svg+xml;charset=utf-8,${encodeURIComponent(svg)}`;

async function main() {
  const args = process.argv.slice(2);
  const ci = args.indexOf("--chrome");
  const given = ci >= 0 ? args.splice(ci, 2)[1] : undefined;
  const here = dirname(fileURLToPath(import.meta.url));
  const dir = resolve(args[0] ?? join(here, "../../../data/machinability/pictures"));
  const files = (await readdir(dir)).filter((f) => f.endsWith(".svg")).sort();
  assert.ok(files.length > 0, `no .svg in ${dir}`);

  const browser = await launch(findChrome(given));
  let ws;
  const timer = setTimeout(() => {
    console.error("svg-labels: no result in 120 s");
    process.exit(1);
  }, 120_000);
  try {
    const conn = await connect(browser);
    ws = conn.ws;
    const { api } = conn;
    await api.send("Page.enable");
    const measure = async (url) => {
      await api.send("Page.navigate", { url });
      for (let i = 0; i < 100; i += 1) {
        const r = await api.send("Runtime.evaluate", { expression: "document.readyState", returnByValue: true });
        if (r.result?.value === "complete") break;
        await sleep(50);
      }
      // Let the fonts settle, so that the boxes are those of the drawn text.
      await api.send("Runtime.evaluate", { expression: "document.fonts ? document.fonts.ready.then(() => 0) : 0", awaitPromise: true });
      const r = await api.send("Runtime.evaluate", { expression: MEASURE, returnByValue: true });
      if (r.exceptionDetails) throw new Error(`${url}: ${r.exceptionDetails.exception?.description ?? r.exceptionDetails.text}`);
      return r.result.value;
    };

    // Self-check: the test catches a clipped label and two labels on top of each other.
    for (const [kind, svg] of Object.entries(BAD)) {
      const f = faults(await measure(dataUrl(svg)));
      assert.equal(f.length, 1, `self-check ${kind}: expected one fault, got ${JSON.stringify(f)}`);
      assert.match(f[0], kind === "clipped" ? /runs past the viewBox/ : /overlaps/, `self-check ${kind}`);
    }

    const bad = [];
    let labels = 0;
    for (const f of files) {
      const m = await measure(pathToFileURL(join(dir, f)).href);
      labels += m.labels.length;
      for (const x of faults(m)) bad.push(`${f}: ${x}`);
    }
    assert.deepEqual(bad, [], `labels that do not fit:\n${bad.join("\n")}`);
    console.log(`svg-labels: ${files.length} pictures, ${labels} labels inside the viewBox, none overlapping; self-check caught the clipped and the overlapping label`);
  } finally {
    clearTimeout(timer);
    ws?.close();
    await close(browser);
  }
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  main().catch((e) => {
    console.error(e.message ?? e);
    process.exit(1);
  });
}
