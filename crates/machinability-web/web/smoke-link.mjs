// Headless-browser checks of a part from a link (CamCraftLabs#429), run by smoke.mjs of the machinability
// and of the moldability page: a test part of this repository by its public address on GitHub (a real
// request) is checked end to end, from ?url= and from the link box; a SolidCraft design from a link is
// checked as a dropped one is (CamCraftLabs#430); a site that does not allow the request gives the
// plain message. Original code on the DevTools protocol. `evaluate`, `until` and `shown` are the
// calling smoke.mjs's.

import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { PLUGIN_TIP } from "./design-file.js";

// Each part at a fixed commit of main, so the address never changes. If a part changes after it,
// expected.json follows the new file and the commit must move with it: `blob` is the git blob id of
// the file at the commit. smoke-link.test.mjs checks that the file in the working tree still has it
// (no network), and checkLink that the linked file is the one in the working tree.
// `design`: the same part as a SolidCraft design, with the same findings.
const ROOT = new URL("../../../", import.meta.url);
const raw = (commit, path, blob) => ({ path, blob, url: `https://raw.githubusercontent.com/mkinney/CamCraftLabs/${commit}/${path}` });
// The machinability page's part (the default) and the part of its "example" button.
export const SHARP = {
  ...raw("7c4f4d9d57e567ff109a86c849d14800f035a7e4", "data/machinability/parts/sharp_corner.step", "09c54a2bd7814fdd35cdcaa7267639609b1294e0"),
  name: "sharp_corner.step",
  design: "tools/solidcraft-parts/designs/sharp_corner.sc",
  example: "example.step",
};
// The moldability page's part (CamCraftLabs#428) and the part of its "example" button.
export const MOLD_PART = {
  ...raw("7e17cae0056ac2c21de0dbe46074edc49025f2fb", "data/mold/parts/rib.step", "6e1f07de6d6f5b22e8605ee8f8925bd50d6de1be"),
  name: "rib.step",
  design: "tools/mold-parts/designs/rib.sc",
  example: "undercut.step",
};
// A site that answers, but with no Access-Control-Allow-Origin header: the browser itself refuses.
const CLOSED = "https://closed.example/part.step";
const REFUSED = "closed.example does not let this page read the file, or it did not answer. Download it, then drop it here.";

const paste = (link) => `(() => {
  document.getElementById("link").value = ${JSON.stringify(link)};
  document.getElementById("link-open").click();
})()`;

// GitHub's file host now and then answers 429 or 5xx to one request and the file to the next
// (CamCraftLabs#1199). Only such an answer is asked for again, after each of these waits; every other
// one counts at once.
const WAITS = [5_000, 10_000, 20_000];
const pause = (ms) => new Promise((done) => setTimeout(done, ms));
const BUSY_STATUS = /^raw\.githubusercontent\.com did not give the file \(HTTP (429|5\d\d)\)/;
const BUSY_CONSOLE = /^network: Failed to load resource: the server responded with a status of (429|5\d\d)\b/;

// The bytes of the file at `url`, asked for from Node.
export async function pinnedFile(url, { get = fetch, waits = WAITS, sleep = pause } = {}) {
  for (let i = 0; ; i += 1) {
    const r = await get(url);
    if (r.ok) return new Uint8Array(await r.arrayBuffer());
    const busy = r.status === 429 || r.status >= 500;
    assert.ok(busy && i < waits.length, `${url}: HTTP ${r.status}, asked ${i + 1} time(s)`);
    await sleep(waits[i]);
  }
}

// Opens a link in the page (`open`) and gives the page's answer (`answer`, its status line). Chrome
// writes each bad answer to the console too: those lines are taken out of `errors` for the tries that
// are repeated, and only those.
export async function openLink(open, answer, errors, { waits = WAITS, sleep = pause } = {}) {
  for (let i = 0; ; i += 1) {
    const before = errors.length;
    await open();
    const s = await answer();
    if (!BUSY_STATUS.test(s) || i >= waits.length) return s;
    await sleep(waits[i]);
    errors.push(...errors.splice(before).filter((e) => !BUSY_CONSOLE.test(e)));
  }
}

const escape = (s) => s.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");

// `want`: the findings of the part as `shown` gives them (an empty result is []). `errors`: the
// console errors so far; the ones that Chrome itself writes for the refused request are taken out.
// `part`: the linked part, its design and the file name of the page's "example" button. `done(s, name)`:
// whether `s` is the status of the checked part `name`. `tip`: what the page adds after a design's
// result. Loads the page anew first, so the settings are the defaults; leaves it at its plain
// address. Returns one line for the report.
export async function checkLink({ api, evaluate, until, shown, errors, url, want, part = SHARP, done = null, tip = PLUGIN_TIP }) {
  const isDone = done ?? ((s, name) => new RegExp(`^${escape(name)}: \\d+ problems? in ${want.length} places? `).test(s));
  // The pinned commit must hold the part this checkout has (CamCraftLabs#429).
  const pinned = await pinnedFile(part.url);
  const here = new Uint8Array(await readFile(new URL(part.path, ROOT)));
  assert.deepEqual(pinned, here, `${part.url} is not the file in this checkout; move its commit (and blob) to one with this file`);
  const query = () => evaluate("location.search");
  const checked = async (where, open, link = part.url, ms = undefined) => {
    const name = link.split("/").pop();
    // "does not let" is also what a lost connection gives: stop waiting at once and say so.
    const answer = () => until((x) => x.startsWith(`${name}: `) || /does not let|did not (give|work)|Cannot (check|read)/.test(x), where, ms);
    const s = await openLink(open, answer, errors);
    assert.ok(isDone(s, name), `${where}: ${s}`);
    const r = await shown();
    assert.deepEqual(r.rules, want, `${where}: the findings of ${part.name}`);
    assert.ok(r.scoreShown && r.again, `${where}: score shown, "check again" on`);
    assert.equal(await query(), `?url=${encodeURIComponent(link)}`, `${where}: the address can be shared`);
    return s;
  };
  await checked("?url=", () => api.send("Page.navigate", { url: `${url}?url=${encodeURIComponent(part.url)}` }));
  assert.equal(await evaluate(`document.getElementById("link").value`), part.url, "the box shows the shared link");

  const before = errors.length;
  // A site that allows every page, with the same part as a design. Answered here, not on the network.
  const designUrl = `https://open.example/${part.design.split("/").pop()}`;
  const design = (await readFile(new URL(part.design, ROOT))).toString("base64");
  await api.send("Fetch.enable", { patterns: [{ urlPattern: "https://closed.example/*" }, { urlPattern: "https://open.example/*" }] });
  let asked = 0;
  api.on((m) => {
    if (m.method !== "Fetch.requestPaused") return;
    const { requestId, request } = m.params;
    const answer = { requestId, responseCode: 200, body: Buffer.from("ISO-10303-21;").toString("base64") };
    if (request.url === designUrl) Object.assign(answer, { body: design, responseHeaders: [{ name: "Access-Control-Allow-Origin", value: "*" }] });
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

  // A design from a link: made into STEP in the page, the findings of its STEP file, the plugin as a tip.
  const s = await checked("a linked design", () => evaluate(paste(designUrl)), designUrl, 240_000);
  assert.ok(s.endsWith(tip), `the plugin is a tip after the result: ${s}`);
  await api.send("Fetch.disable");

  await checked("the link box", () => evaluate(paste(part.url)));
  // Another part takes the link out of the address.
  await evaluate(`document.getElementById("example").click()`);
  await until((x) => x.startsWith(`${part.example}: `), "the example after a link");
  assert.equal(await query(), "", "the address has no link after another part");
  return `link: ${part.name} from raw GitHub checked from ?url= and from the box, and its design from a link (${want.length} findings each); a refused request gives the plain message`;
}
