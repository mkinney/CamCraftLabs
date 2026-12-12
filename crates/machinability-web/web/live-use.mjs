// The use part of the live page check (CamCraftLabs#338, item 6): on the deployed machinability page
// the WebAssembly checker loads, a part chosen in the file input is checked, and "Apply fix" rounds
// its sharp inside corners and offers the changed STEP file. The same flow as the local smoke test
// (smoke.mjs, CamCraftLabs#264), run against the live site or a pull request preview. Original code.

import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { sleep } from "./chrome.mjs";
import { cdpDriver, checkWheelAndFull } from "./full-checks.mjs";

export const PART = resolve(dirname(fileURLToPath(import.meta.url)), "../../../data/machinability/parts/sharp_corner.step");
export const READY = /^Ready\. Drop a STEP file or a SolidCraft design, or choose one\.$/;
const CHECKED = /^sharp_corner\.step: \d+ problems? in \d+ places? /;
const FIXED = /^sharp_corner-fixed\.step: .*\b0 left\.$/;

// The findings of the use check; an empty list is a pass. Exported for live-test.test.mjs.
export function useProblems(r) {
  const bad = [];
  if (!READY.test(r.ready ?? "")) bad.push(`the checker did not load (WebAssembly): status "${r.ready ?? ""}"`);
  else if (!CHECKED.test(r.checked ?? "")) bad.push(`checking sharp_corner.step gave no result: status "${r.checked ?? ""}"`);
  else if (!FIXED.test(r.fixed ?? "")) bad.push(`Apply fix did not round the corners: status "${r.fixed ?? ""}"`);
  else if (r.download !== "sharp_corner-fixed.step" || !String(r.href ?? "").startsWith("blob:"))
    bad.push(`Apply fix offers no download of sharp_corner-fixed.step: ${JSON.stringify({ download: r.download, href: r.href })}`);
  else if (!r.full) bad.push(`the wheel or the full screen of the 3D view: ${r.fullError ?? "not checked"}`);
  return bad;
}

// Runs the flow in the open page. EVALUATE runs an expression in the page; API is the DevTools
// connection (for the file input). Returns the statuses that useProblems judges.
export async function checkUse(api, evaluate, part = PART) {
  await api.send("Emulation.setDeviceMetricsOverride", { width: 1280, height: 800, deviceScaleFactor: 1, mobile: false });
  const status = () => evaluate(`document.getElementById("status")?.textContent ?? ""`).catch(() => "");
  const until = async (test, ms = 90_000) => {
    let s = "";
    for (const deadline = Date.now() + ms; Date.now() < deadline; await sleep(200)) {
      s = await status();
      if (s && test(s)) return s;
    }
    return s;
  };
  const out = { ready: await until((s) => READY.test(s) || s.startsWith("The reader did not load")) };
  if (!READY.test(out.ready)) return out;
  const { root } = await api.send("DOM.getDocument");
  const { nodeId } = await api.send("DOM.querySelector", { nodeId: root.nodeId, selector: "#file" });
  await api.send("DOM.setFileInputFiles", { nodeId, files: [part] });
  out.checked = await until((s) => /^sharp_corner\.step: /.test(s) || s.startsWith("Cannot check"));
  if (!CHECKED.test(out.checked)) return out;
  await evaluate(`document.getElementById("fix-all").click()`);
  out.fixed = await until((s) => /^sharp_corner-fixed\.step: /.test(s) || s.startsWith("Cannot apply"));
  const link = await evaluate(`(() => { const a = document.getElementById("fix-download"); return { href: a?.getAttribute("href") ?? null, download: a?.getAttribute("download") ?? null }; })()`);
  // CamCraftLabs#382: on the deployed page too, the wheel zooms the view and not the page, and the
  // Full screen button enters and leaves.
  const screen = await checkWheelAndFull(cdpDriver(api, evaluate)).then((full) => ({ full }), (e) => ({ fullError: e.message }));
  return { ...out, ...link, ...screen };
}
