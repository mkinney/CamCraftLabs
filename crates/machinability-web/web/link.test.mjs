// Tests of link.js (CamCraftLabs#429): which links are read, the size and type checks, the plain
// message when a site refuses, and the Workshop's index (a made-up one in its documented form). No
// network: `get` stands in for the request. Original code; Node 20 or later.
// Usage: node --test crates/machinability-web/web/link.test.mjs

import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import test from "node:test";
import { MAX_FILE_MB, notChecked } from "./files.js";
import { WORKSHOP_AGREED, createLinkBox, createLinkFlow, fetchPart, linkName, pageAddress, parseLink, pickFile, sharedLink, workshopModel } from "./link.js";

const STEP = "ISO-10303-21;\n";
const PART = "https://files.example/parts/my%20part.step";
// Answers each address from `pages`; notes what was asked.
function site(pages) {
  const asked = [];
  const get = async (url) => {
    asked.push(url);
    const p = pages[url];
    if (!p) throw new TypeError("Failed to fetch"); // what a browser gives for CORS and for no answer
    return p instanceof Response ? p : new Response(p);
  };
  return { asked, get };
}
const open = (link, pages, more) => {
  const s = site(pages);
  return fetchPart(link, notChecked, { get: s.get, ...more }).then((r) => ({ ...r, asked: s.asked }));
};

test("a link to a STEP file gives the file, named as in the link", async () => {
  const r = await open(` ${PART}?v=2 `, { [`${PART}?v=2`]: STEP });
  assert.equal(r.error, undefined);
  assert.equal(r.file.name, "my part.step");
  assert.equal(await r.file.text(), STEP);
});

test("the request sends no cookies, no sign-in and no referrer", async () => {
  const real = globalThis.fetch;
  const calls = [];
  globalThis.fetch = async (...a) => (calls.push(a), new Response(STEP));
  try {
    assert.ok((await fetchPart(PART, notChecked)).file);
  } finally {
    globalThis.fetch = real;
  }
  assert.deepEqual(calls, [[PART, { credentials: "omit", referrerPolicy: "no-referrer" }]]);
});

test("a file's page on GitHub is read as the file", () => {
  const raw = "https://raw.githubusercontent.com/o/r/main/a/b.step";
  for (const kind of ["blob", "raw"]) assert.equal(parseLink(`https://github.com/o/r/${kind}/main/a/b.step`).href, raw);
  assert.equal(parseLink("https://github.com/o/r/releases/download/v1/b.step").hostname, "github.com");
});

test("text that is no public https link is refused and nothing is asked", async () => {
  for (const [link, says] of [
    ["part.step", /not a link/],
    ["http://files.example/a.step", /Only https/],
    ["file:///a.step", /Only https/],
    ["javascript:alert(1)", /Only https/],
    ["https://me:secret@files.example/a.step", /sign-in/],
  ]) {
    const r = await open(link, {});
    assert.match(r.error, says, link);
    assert.deepEqual(r.asked, [], link);
  }
});

test("a file of another type is refused by its name, before it is asked for", async () => {
  for (const name of ["notes.txt", "part.stl", "download"]) {
    const r = await open(`https://files.example/${name}`, {});
    assert.equal(r.error, `${name} is not a STEP file or a SolidCraft design. Link to a file that ends in .step, .stp, .sc or .solidcraft.`);
    assert.deepEqual(r.asked, []);
  }
  const none = await open("https://files.example/", {});
  assert.match(none.error, /^That was not a file\. Link to a STEP file/);
  assert.equal(linkName(new URL("https://files.example/%E0.step")), "%E0.step");
});

test("a site that refuses the request gets the plain message", async () => {
  const r = await open(PART, {});
  assert.equal(r.error, "files.example does not let this page read the file, or it did not answer. Download it, then drop it here.");
  assert.equal(r.file, undefined);
});

test("an HTTP error and a web page instead of a file are said as such", async () => {
  assert.match((await open(PART, { [PART]: new Response("", { status: 404 }) })).error, /did not give the file \(HTTP 404\)/);
  const html = new Response("<p>Sign in</p>", { headers: { "content-type": "text/html; charset=utf-8" } });
  assert.match((await open(PART, { [PART]: html })).error, /sent a web page, not a file/);
});

// A body of `mb` MB given in 1 MB pieces; counts the pieces that were taken.
function big(mb, headers = {}) {
  const taken = { mb: 0 };
  const body = new ReadableStream({
    pull(c) {
      if (taken.mb === mb) return c.close();
      taken.mb += 1;
      c.enqueue(new Uint8Array(1024 * 1024));
    },
  });
  return { taken, response: new Response(body, { headers }) };
}
const OVER = "my part.step is larger than 64 MB, the most this page reads. It was not read.";

test("a file over the limit is refused by its stated length, unread", async () => {
  const b = big(200, { "content-length": String(200 * 1024 * 1024) });
  assert.equal((await open(PART, { [PART]: b.response })).error, OVER);
  assert.ok(b.taken.mb <= 1, `${b.taken.mb} MB taken`);
});

test("without a stated length the download stops at the limit; a file of exactly the limit is taken", async () => {
  const b = big(200);
  assert.equal((await open(PART, { [PART]: b.response })).error, OVER);
  assert.ok(b.taken.mb <= MAX_FILE_MB + 2, `${b.taken.mb} MB taken`);
  assert.equal((await open(PART, { [PART]: big(MAX_FILE_MB).response })).file.size, MAX_FILE_MB * 1024 * 1024);
});

test("a download that breaks off is said as such", async () => {
  const body = new ReadableStream({ pull: (c) => c.error(new Error("reset")) });
  assert.match((await open(PART, { [PART]: new Response(body) })).error, /^The download from files\.example stopped\./);
});

test("a linked design is given to the page, which checks it as a dropped one (CamCraftLabs#430)", async () => {
  for (const name of ["a.sc", "a.solidcraft"]) {
    const url = `https://files.example/${name}`;
    const r = await open(url, { [url]: "PK" });
    assert.equal(r.error, undefined);
    assert.equal(r.file.name, name);
    assert.equal(await r.file.text(), "PK");
    assert.equal(notChecked(r.file, "Link to"), null, "no plugin pointer in place of a result");
  }
});

// The Workshop's index in its documented form.
const PAGE = "https://workshop.solidcraft.io/model/Maker/bracket";
const INDEX = "https://workshop.solidcraft.io/api/index.json";
const DOWNLOAD = "https://workshop.solidcraft.io/api/files/3/download";
const hash = (s) => createHash("sha256").update(s).digest("hex");
const file = (name, role, url, text = STEP) => ({ name, role, size: text.length, sha256: hash(text), url });
const index = (more = {}) => ({
  items: [
    { id: "b", kind: "plugin", owner: "maker", slug: "bracket", versions: [] },
    {
      id: "bracket",
      kind: "model",
      owner: "maker",
      slug: "bracket",
      versions: [
        { version: "1.9.0", files: [file("old.step", "preview", "https://workshop.solidcraft.io/api/files/1/download")] },
        { version: "1.10.0", files: [file("bracket.sc", "design", "https://workshop.solidcraft.io/api/files/2/download"), file("bracket.step", "preview", DOWNLOAD)] },
      ],
    },
  ],
  ...more,
});
const MODEL = { owner: "maker", slug: "bracket" };

test("a Workshop model page is not read until its maintainers agree", async () => {
  assert.equal(WORKSHOP_AGREED, false, "turn this on only with a link to the maintainers' answer in the decision file");
  const r = await open(PAGE, {});
  assert.equal(r.error, "This page does not read SolidCraft Workshop pages yet. Download the model there, then drop it here.");
  assert.deepEqual(r.asked, []);
});

test("switched on, a Workshop model page gives the STEP file of its newest version", async () => {
  const r = await open(PAGE, { [INDEX]: JSON.stringify(index()), [DOWNLOAD]: STEP }, { workshop: true });
  assert.equal(r.error, undefined);
  assert.equal(r.file.name, "bracket.step");
  assert.deepEqual(r.asked, [INDEX, DOWNLOAD]);
  const refused = await open(PAGE, {}, { workshop: true });
  assert.match(refused.error, /^workshop\.solidcraft\.io does not let this page read the file/);
  const changed = await open(PAGE, { [INDEX]: JSON.stringify(index()), [DOWNLOAD]: "other" }, { workshop: true });
  assert.match(changed.error, /not the file that the Workshop lists/);
  const broken = await open(PAGE, { [INDEX]: "{" }, { workshop: true });
  assert.match(broken.error, /does not read/);
});

test("a withdrawn version or file, and a file from elsewhere, are not used", () => {
  const block = (r) => index({ revoked: [{ id: "bracket", severity: "block", ...r }] });
  assert.equal(pickFile(index(), MODEL).name, "bracket.step");
  assert.equal(pickFile(block({ version: "1.10.0" }), MODEL).name, "old.step");
  assert.throws(() => pickFile(block({}), MODEL), /no file to check/);
  assert.throws(() => pickFile(index({ revoked: [{ id: "x", severity: "block", sha256: [hash(STEP)] }] }), MODEL), /withdrawn/);
  // A hash listed as one string is matched whole, not as a substring (CamCraftLabs#429).
  assert.throws(() => pickFile(index({ revoked: [{ id: "x", severity: "block", sha256: hash(STEP) }] }), MODEL), /withdrawn/);
  assert.equal(pickFile(index({ revoked: [{ id: "x", severity: "block", sha256: `x${hash(STEP)}x` }] }), MODEL).name, "bracket.step", "a substring of a hash is not the hash");
  assert.throws(() => pickFile(index({ delisted: [{ id: "bracket" }] }), MODEL), /lists no model/);
  assert.throws(() => pickFile(index(), { owner: "maker", slug: "none" }), /lists no model/);
  const away = index();
  away.items[1].versions[1].files = [file("a.sc", "design", "https://files.example/a.sc")];
  assert.throws(() => pickFile(away, MODEL), /not on the Workshop/);
});

test("only a Workshop model page is a model", () => {
  assert.deepEqual(workshopModel(new URL(`${PAGE}/`)), MODEL);
  assert.equal(workshopModel(new URL("https://files.example/model/maker/bracket")), null);
  assert.throws(() => workshopModel(new URL("https://workshop.solidcraft.io/plugin/maker/gears")), /is a plugin, not a model/);
});

test("?url= round-trips, with a query of its own", () => {
  const link = "https://files.example/a b.step?x=1&y=2#z";
  const address = pageAddress("/machinability/", link);
  assert.equal(sharedLink(address.slice(address.indexOf("?"))), link);
  assert.equal(pageAddress("/machinability/", null), "/machinability/");
  for (const none of ["", "?url=", "?other=1"]) assert.equal(sharedLink(none), null, none);
});

test("the box opens its link on the button and on Enter, once the page is ready", () => {
  const button = Object.assign(new EventTarget(), { disabled: true });
  const input = Object.assign(new EventTarget(), { value: ` ${PART} ` });
  const opened = [];
  const box = createLinkBox({ input, button }, (t) => opened.push(t));
  const enter = () => input.dispatchEvent(Object.assign(new Event("keydown"), { key: "Enter" }));
  enter();
  assert.deepEqual(opened, []);
  box.ready();
  enter();
  button.dispatchEvent(new Event("click"));
  input.value = " ";
  enter();
  assert.deepEqual(opened, [PART, PART]);
});

// The page's link wiring (createLinkFlow): the address always names the part being checked, a fault
// that is no plain message is said, and a good link goes to useFile as a dropped file. The page's
// location and history stand in as plain objects; the request is a stub. Original code; Node 20+.
function flowPage(search = "", more = {}) {
  const state = { address: null, status: "", count: 0 };
  const input = { value: "", addEventListener: () => {} };
  const button = { disabled: true, addEventListener: () => {} };
  const used = [];
  const saved = { location: globalThis.location, history: globalThis.history, fetch: globalThis.fetch };
  globalThis.location = { pathname: "/labs/machinability/", search };
  globalThis.history = { replaceState: (_s, _t, url) => { state.address = url; } };
  const flow = createLinkFlow({ input, button }, {
    pick: () => ++state.count,
    fresh: (mine) => mine === state.count,
    useFile: async (f, how, link) => { used.push([f, how, link]); },
    clear: (write) => { state.status = write(); },
    say: (write) => { state.status = write(); },
    check: notChecked,
    ...more,
  });
  return {
    flow, state, input, used,
    restore() {
      globalThis.location = saved.location;
      globalThis.history = saved.history;
      globalThis.fetch = saved.fetch;
    },
  };
}
const PLAIN = "/labs/machinability/";

test("a good link from ?url= goes to useFile as a dropped file", async () => {
  const link = "https://files.example/my part.step";
  const p = flowPage(`?url=${encodeURIComponent(link)}`);
  globalThis.fetch = async () => new Response(STEP);
  try {
    await p.flow.openShared();
    assert.equal(p.used.length, 1);
    const [f, how, given] = p.used[0];
    assert.equal(how, "Link to");
    assert.equal(given, link);
    assert.equal(f.name, "my part.step");
    assert.equal(await f.text(), STEP);
    assert.equal(p.input.value, link, "the box shows the shared link");
    assert.equal(p.state.address, null, "useFile sets the address itself; the flow leaves it to useFile");
  } finally {
    p.restore();
  }
});

test("a refused link takes the link out of the address and says so", async () => {
  const p = flowPage(`?url=${encodeURIComponent("https://files.example/gone.step")}`);
  globalThis.fetch = async () => new Response(null, { status: 404 });
  try {
    await p.flow.openShared();
    assert.equal(p.state.address, PLAIN, "the address no longer names a part");
    assert.match(p.state.status, /did not give the file \(HTTP 404\)/);
    assert.equal(p.used.length, 0);
  } finally {
    p.restore();
  }
});

test("a page that keeps more in its address keeps it when a link fails (the press, CamCraftLabs#1672)", async () => {
  const address = (path, link) => `${pageAddress(path, link)}${link ? "&" : "?"}press=tormach`;
  const p = flowPage(`?url=${encodeURIComponent("https://files.example/gone.step")}&press=tormach`, { address });
  globalThis.fetch = async () => new Response(null, { status: 404 });
  try {
    await p.flow.openShared();
    assert.equal(p.state.address, `${PLAIN}?press=tormach`);
    p.flow.showAddress(PART);
    assert.equal(p.state.address, `${pageAddress(PLAIN, PART)}&press=tormach`);
  } finally {
    p.restore();
  }
});

test("a fault that is no plain message is said, not left hanging", async () => {
  const p = flowPage(`?url=${encodeURIComponent(PART)}`, { check: () => { throw new TypeError("boom"); } });
  try {
    await p.flow.openShared();
    assert.equal(p.state.address, PLAIN);
    assert.match(p.state.status, /The link did not work: boom/);
  } finally {
    p.restore();
  }
});

test("a newer file or link wins over one still coming", async () => {
  const SLOW = "https://files.example/slow.step";
  const GONE = "https://files.example/gone.step";
  const p = flowPage();
  let letIt;
  const slow = new Promise((resolve) => { letIt = resolve; });
  globalThis.fetch = async (url) => {
    if (url === SLOW) { await slow; return new Response(STEP); }
    return new Response(null, { status: 404 });
  };
  try {
    globalThis.location.search = `?url=${encodeURIComponent(SLOW)}`;
    const first = p.flow.openShared();
    globalThis.location.search = `?url=${encodeURIComponent(GONE)}`;
    await p.flow.openShared();
    assert.match(p.state.status, /did not give/);
    letIt();
    await first;
    assert.equal(p.used.length, 0, "the slow link's file does not arrive after a newer one");
    assert.match(p.state.status, /did not give/, "the newer answer stands");
  } finally {
    p.restore();
  }
});

test("the plain address opens nothing", async () => {
  const p = flowPage();
  await p.flow.openShared();
  assert.equal(p.used.length, 0);
  assert.equal(p.state.status, "");
  assert.equal(p.state.address, null);
});
