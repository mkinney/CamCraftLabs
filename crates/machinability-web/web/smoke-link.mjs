// Headless-browser checks of a part from a link (CamCraftLabs#429), run by smoke.mjs of the machinability
// and of the moldability page: a test part of this repository by its public address on GitHub (a real
// request) is checked end to end, from ?url= and from the link box; on the page that reads designs, a
// SolidCraft design from a link is checked as a dropped one is (CamCraftLabs#430); a site that does not
// allow the request gives the plain message. Original code on the DevTools protocol. `evaluate`,
// `until` and `shown` are the calling smoke.mjs's.

import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { PLUGIN_TIP } from "./design-file.js";
import { readDesign } from "./smoke-designs.mjs";

// Each part at a fixed commit of main, so the address never changes. If a part changes after it,
// expected.json follows the new file and the commit must move with it: `blob` is the git blob id of
// the file at the commit. smoke-link.test.mjs checks that the file in the working tree still has it
// (no network), and checkLink that the linked file is the one in the working tree.
const ROOT = new URL("../../../", import.meta.url);
const raw = (commit, path, blob) => ({ path, blob, url: `https://raw.githubusercontent.com/mkinney/CamCraftLabs/${commit}/${path}` });
// The machinability page's part (the default) and the part of its "example" button. `design`: the same
// part as a SolidCraft design (smoke-designs.mjs), for the page that reads designs.
export const SHARP = {
  ...raw("7c4f4d9d57e567ff109a86c849d14800f035a7e4", "data/machinability/parts/sharp_corner.step", "09c54a2bd7814fdd35cdcaa7267639609b1294e0"),
  name: "sharp_corner.step",
  example: "example.step",
  design: "sharp_corner",
};
// The moldability page's part (CamCraftLabs#428) and the part of its "example" button. No `design`: that
// page does not read designs.
export const MOLD_PART = {
  ...raw("7e17cae0056ac2c21de0dbe46074edc49025f2fb", "data/mold/parts/rib.step", "6e1f07de6d6f5b22e8605ee8f8925bd50d6de1be"),
  name: "rib.step",
  example: "undercut.step",
};
// A site that answers, but with no Access-Control-Allow-Origin header: the browser itself refuses.
const CLOSED = "https://closed.example/part.step";
const REFUSED = "closed.example does not let this page read the file, or it did not answer. Download it, then drop it here.";
// A site that allows every page, with the same part as a design. Answered here, not on the network.
const DESIGN = "https://open.example/sharp_corner.sc";

const paste = (link) => `(() => {
  document.getElementById("link").value = ${JSON.stringify(link)};
  document.getElementById("link-open").click();
})()`;

const escape = (s) => s.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");

// `want`: the findings of the part as `shown` gives them (an empty result is []). `errors`: the
// console errors so far; the ones that Chrome itself writes for the refused request are taken out.
// `part`: the linked part, its file name and the file name of the page's "example" button. `done`: the
// status of a checked part. Loads the page anew first, so the settings are the defaults; leaves it at
// its plain address. Returns one line for the report.
export async function checkLink({ api, evaluate, until, shown, errors, url, want, part = SHARP, done = null }) {
  const isDone = done ?? ((s, name) => new RegExp(`^${escape(name)}: \\d+ problems? in ${want.length} places? `).test(s));
  // The pinned commit must hold the part this checkout has (CamCraftLabs#429).
  const pinned = new Uint8Array(await (await fetch(part.url)).arrayBuffer());
  const here = new Uint8Array(await readFile(new URL(part.path, ROOT)));
  assert.deepEqual(pinned, here, `${part.url} is not the file in this checkout; move its commit (and blob) to one with this file`);
  const query = () => evaluate("location.search");
  const checked = async (where, link = part.url, ms = undefined) => {
    const name = link.split("/").pop();
    // "does not let" is also what a lost connection gives: stop waiting at once and say so.
    const s = await until((x) => x.startsWith(`${name}: `) || /does not let|did not (give|work)|Cannot (check|get|read)/.test(x), where, ms);
    assert.ok(isDone(s, name), `${where}: ${s}`);
    const r = await shown();
    assert.deepEqual(r.rules, want, `${where}: the findings of ${part.name}`);
    assert.ok(r.scoreShown && r.again, `${where}: score shown, "check again" on`);
    assert.equal(await query(), `?url=${encodeURIComponent(link)}`, `${where}: the address can be shared`);
    return s;
  };
  await api.send("Page.navigate", { url: `${url}?url=${encodeURIComponent(part.url)}` });
  await checked("?url=");
  assert.equal(await evaluate(`document.getElementById("link").value`), part.url, "the box shows the shared link");

  const before = errors.length;
  const design = part.design && (await readDesign(part.design)).toString("base64");
  await api.send("Fetch.enable", { patterns: [{ urlPattern: "https://closed.example/*" }, { urlPattern: "https://open.example/*" }] });
  let asked = 0;
  api.on((m) => {
    if (m.method !== "Fetch.requestPaused") return;
    const { requestId, request } = m.params;
    const answer = { requestId, responseCode: 200, body: Buffer.from("ISO-10303-21;").toString("base64") };
    if (request.url === DESIGN) Object.assign(answer, { body: design, responseHeaders: [{ name: "Access-Control-Allow-Origin", value: "*" }] });
    else asked += 1;
    api.send("Fetch.fulfillRequest", answer).catch(() => {});
  });
  await evaluate(paste(CLOSED));
  const refused = await until((x) => !x.startsWith(part.name) && !x.startsWith("Getting the file"), "a refused link");
  assert.equal(refused, REFUSED);
  assert.equal(asked, 1, "the request went out: the policy of the page allows it, the site does not");
  const r = await shown();
  assert.deepEqual([r.rules, r.scoreShown, r.again], [[], false, false], "a refused link clears the old result");
  assert.equal(await query(), "", "a refused link takes the earlier link out of the address");
  for (const e of errors.splice(before)) assert.match(e, /closed\.example|net::ERR_FAILED/, "only the refused request is in the console");

  if (design) {
    // A design from a link: made into STEP in the page, the findings of its STEP file, the plugin as a tip.
    await evaluate(paste(DESIGN));
    const s = await checked("a linked design", DESIGN, 240_000);
    assert.ok(s.endsWith(PLUGIN_TIP), `the plugin is a tip after the result: ${s}`);
  }
  await api.send("Fetch.disable");

  await evaluate(paste(part.url));
  await checked("the link box");
  // Another part takes the link out of the address.
  await evaluate(`document.getElementById("example").click()`);
  await until((x) => x.startsWith(`${part.example}: `), "the example after a link");
  assert.equal(await query(), "", "the address has no link after another part");
  const also = design ? ", and its design from a link" : "";
  return `link: ${part.name} from raw GitHub checked from ?url= and from the box${also} (${want.length} findings); a refused request gives the plain message`;
}
