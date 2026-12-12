// Headless-browser checks of a part from a link (CamCraftLabs#429), run by smoke.mjs: a test part of
// this repository by its public address on GitHub (a real request) is checked end to end, from ?url=
// and from the link box; a site that does not allow the request gives the plain message. Original
// code on the DevTools protocol. `evaluate`, `until` and `shown` are smoke.mjs's.

import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { fileURLToPath } from "node:url";

// A fixed commit of this repository. checkLink holds the pin honest: the part at this commit must
// be the file in this checkout, so expected.json keeps describing the part the test checks. When the
// part changes, move COMMIT to a commit whose blob is the new file.
const COMMIT = "7c4f4d9d57e567ff109a86c849d14800f035a7e4";
const PART = `https://raw.githubusercontent.com/mkinney/CamCraftLabs/${COMMIT}/data/machinability/parts/sharp_corner.step`;
const PART_FILE = fileURLToPath(new URL("../../../data/machinability/parts/sharp_corner.step", import.meta.url));
// A site that answers, but with no Access-Control-Allow-Origin header: the browser itself refuses.
const CLOSED = "https://closed.example/part.step";
const REFUSED = "closed.example does not let this page read the file, or it did not answer. Download it, then drop it here.";

const paste = (link) => `(() => {
  document.getElementById("link").value = ${JSON.stringify(link)};
  document.getElementById("link-open").click();
})()`;

// `want`: the rules of sharp_corner in expected.json. `errors`: the console errors so far; the ones
// that Chrome itself writes for the refused request are taken out. Loads the page anew first, so the
// settings are the defaults; leaves it at its plain address. Returns one line for the report.
export async function checkLink({ api, evaluate, until, shown, errors, url, want }) {
  // The pinned commit must hold the part this checkout has (CamCraftLabs#429).
  const pinned = new Uint8Array(await (await fetch(PART)).arrayBuffer());
  const here = new Uint8Array(await readFile(PART_FILE));
  assert.deepEqual(pinned, here, `sharp_corner.step at commit ${COMMIT} is not the file in this checkout; move COMMIT to a commit with this blob`);
  const query = () => evaluate("location.search");
  const checked = async (where) => {
    // "does not let" is also what a lost connection gives: stop waiting at once and say so.
    const s = await until((x) => x.startsWith("sharp_corner.step: ") || /does not let|did not give|Cannot check/.test(x), where);
    assert.match(s, new RegExp(`^sharp_corner\\.step: \\d+ problems? in ${want.length} places? `), where);
    const r = await shown();
    assert.deepEqual(r.rules, want, `${where}: the findings of sharp_corner`);
    assert.ok(r.scoreShown && r.again, `${where}: score shown, "check again" on`);
    assert.equal(await query(), `?url=${encodeURIComponent(PART)}`, `${where}: the address can be shared`);
  };
  await api.send("Page.navigate", { url: `${url}?url=${encodeURIComponent(PART)}` });
  await checked("?url=");
  assert.equal(await evaluate(`document.getElementById("link").value`), PART, "the box shows the shared link");

  const before = errors.length;
  await api.send("Fetch.enable", { patterns: [{ urlPattern: "https://closed.example/*" }] });
  let asked = 0;
  api.on((m) => {
    if (m.method !== "Fetch.requestPaused") return;
    asked += 1;
    const body = Buffer.from("ISO-10303-21;").toString("base64");
    api.send("Fetch.fulfillRequest", { requestId: m.params.requestId, responseCode: 200, body }).catch(() => {});
  });
  await evaluate(paste(CLOSED));
  const refused = await until((x) => !x.startsWith("sharp_corner") && !x.startsWith("Getting the file"), "a refused link");
  assert.equal(refused, REFUSED);
  assert.equal(asked, 1, "the request went out: the policy of the page allows it, the site does not");
  assert.equal(await query(), "", "a refused link takes the link out of the address");
  const r = await shown();
  assert.deepEqual([r.rules, r.scoreShown, r.again], [[], false, false], "a refused link clears the old result");
  await api.send("Fetch.disable");
  for (const e of errors.splice(before)) assert.match(e, /closed\.example|net::ERR_FAILED/, "only the refused request is in the console");

  await evaluate(paste(PART));
  await checked("the link box");
  // Another part takes the link out of the address.
  await evaluate(`document.getElementById("example").click()`);
  await until((x) => x.startsWith("example.step: "), "the example after a link");
  assert.equal(await query(), "", "the address has no link after another part");
  return `link: sharp_corner from raw GitHub checked from ?url= and from the box (${want.length} findings); a refused request gives the plain message`;
}
