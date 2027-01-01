// Headless-browser check that the press of the address survives every order of loading (CamCraftLabs#1672),
// run by smoke.mjs: the checker (WebAssembly) is held back while a file, a link or a press comes, and
// the result must be the one of the page that was loaded first. Also a wrong press, a link that fails,
// another process, and back and forward. Original code on the DevTools protocol.

import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { dropAndRead } from "../../machinability-web/web/smoke-drop.mjs";

const PART = "boss.step";
const LINK = `https://open.example/${PART}`; // answered here, not on the network
const GONE = "https://open.example/gone.step"; // answered here with 404
const MK3 = "buster-beagle-mk3";

const STATE = `(() => {
  const text = (id) => document.getElementById(id).textContent;
  const row = document.querySelector("#press-list tbody.chosen");
  return {
    press: document.getElementById("machine").value, chosen: row?.id ?? null,
    label: row?.querySelector(".press-use").getAttribute("aria-label") ?? null,
    search: location.search, status: text("status").replace(/checked in [\\d.]+ s/, "checked"), said: text("press-said"),
    facts: text("facts"), rules: [...document.querySelectorAll("#findings > li.finding .rule")].map((r) => r.textContent),
    same: window.samePage === true,
  };
})()`;

// `errors`: the console errors so far; those that Chrome writes for the 404 made here are taken out.
export async function checkPressLoad({ api, evaluate, until, url, errors }) {
  const bytes = (await readFile(new URL(`../../../data/mold/parts/${PART}`, import.meta.url))).toString("base64");
  let on = true;
  let hold = false;
  let held = []; // the requests for the checker that wait
  let seen = null; // called when the checker is asked for
  api.on((m) => {
    if (!on || m.method !== "Fetch.requestPaused") return;
    const { requestId, request } = m.params;
    const headers = [{ name: "Access-Control-Allow-Origin", value: "*" }];
    if (request.url === LINK) api.send("Fetch.fulfillRequest", { requestId, responseCode: 200, body: bytes, responseHeaders: headers }).catch(() => {});
    else if (request.url === GONE) api.send("Fetch.fulfillRequest", { requestId, responseCode: 404, responseHeaders: headers }).catch(() => {});
    else if (hold) {
      held.push(requestId);
      seen?.();
    } else api.send("Fetch.continueRequest", { requestId }).catch(() => {});
  });
  await api.send("Fetch.enable", { patterns: [{ urlPattern: "*moldability_web.wasm*" }, { urlPattern: "https://open.example/*" }] });

  const go = async (search) => {
    await api.send("Page.navigate", { url: "about:blank" });
    await api.send("Page.navigate", { url: url + search });
  };
  const mark = () => evaluate("window.samePage = true"); // gone when the page is loaded anew
  const loaded = async (search, start = "Ready") => {
    await go(search);
    await until((s) => s.startsWith(start), `the page at ${search}`);
    await mark();
  };
  // Opens the page and stops the checker's request on its way.
  const waiting = async (search) => {
    held = [];
    hold = true;
    const asked = new Promise((ok, fail) => {
      const timer = setTimeout(() => fail(new Error("the page did not ask for the checker")), 60_000);
      seen = () => (clearTimeout(timer), ok());
    });
    await go(search);
    await asked;
    await mark();
    assert.equal(await evaluate(`document.getElementById("machine").options.length`), 1, "the dropdown has no press yet");
  };
  const release = async () => {
    hold = false;
    for (const requestId of held.splice(0)) await api.send("Fetch.continueRequest", { requestId });
  };
  const drop = async () => {
    await evaluate(`document.getElementById("status").textContent = "waiting"`); // not the result before
    return evaluate(`(${dropAndRead(STATE)})("body", "${PART}", "${bytes}")`);
  };
  const click = (id) => evaluate(`document.querySelector('a[data-press="${id}"]').click()`);
  const result = async (what) => {
    await until((s) => s.startsWith(`${PART}: `) && s.includes("(checked in"), what);
    return evaluate(STATE);
  };
  // The page loaded first, then the file: what every other order must give.
  const first = async (search) => {
    await loaded(search);
    await drop();
    return result(`${search}, the page first`);
  };

  const plain = await first("");
  assert.deepEqual([plain.press, plain.search, plain.said], ["", "", ""]);
  const want = await first(`?press=${MK3}`);
  assert.deepEqual([want.press, want.chosen, want.label, want.search], [MK3, `press-${MK3}`, "Chosen: Buster Beagle MK3", `?press=${MK3}`]);
  assert.notEqual(want.facts, plain.facts, "the result shows that the part was checked on the press");
  const tormach = await first("?press=tormach");

  // The file first.
  await waiting(`?press=${MK3}`);
  const early = (await drop()).after;
  assert.equal(early.search, `?press=${MK3}`, "the address keeps the press when a file comes before the checker");
  await release();
  assert.deepEqual(await result("the file first"), want, "the file first");

  // A wrong press: the same words in both orders, also at the next check.
  const wrong = await first("?press=no-such-press");
  assert.deepEqual([wrong.press, wrong.chosen, wrong.search, wrong.facts], ["", null, "?press=no-such-press", plain.facts]);
  assert.ok(wrong.status.endsWith('Checked without a press: this page does not know the press "no-such-press".'), wrong.status);
  await waiting("?press=no-such-press");
  await drop();
  await release();
  assert.deepEqual(await result("a wrong press, the file first"), wrong, "a wrong press, the file first");
  await click(MK3);
  await drop();
  assert.deepEqual(await result("a right press after a wrong one"), want, "a right press after a wrong one");

  // A press chosen by hand while the checker loads: before and after the file, and over another press.
  for (const [search, steps] of [["", [drop, () => click("tormach")]], [`?press=${MK3}`, [() => click("tormach"), drop]]]) {
    await waiting(search);
    for (const step of steps) await step();
    await release();
    assert.deepEqual(await result("chosen while the checker loads"), tormach, `chosen while the checker loads, at "${search}"`);
  }

  // A link in the address, the checker at once and held back, and a press chosen over it meanwhile.
  const both = `?url=${encodeURIComponent(LINK)}&press=`;
  await go(both + MK3);
  await mark();
  const linked = { ...want, search: both + MK3 };
  const { same: _, ...link } = await result("a link and a press");
  assert.deepEqual({ ...link, same: true }, linked, "a link and a press");
  await waiting(both + MK3);
  await release();
  assert.deepEqual(await result("a link, the checker late"), linked, "a link, the checker late");
  await waiting(both + MK3);
  await click("tormach");
  await release();
  assert.deepEqual(await result("a link, another press"), { ...tormach, search: `${both}tormach` }, "a link, another press");

  // A link that fails keeps the press in the address and in the dropdown, for the next file.
  const before = errors.length;
  for (const late of [false, true]) {
    const search = `?press=${MK3}&url=${encodeURIComponent(GONE)}`;
    if (late) await waiting(search);
    else await go(search);
    await release();
    await until((s) => /did not give the file \(HTTP 404\)/.test(s), "a link that fails");
    await mark();
    const failed = await evaluate(STATE);
    assert.deepEqual([failed.press, failed.search], [MK3, `?press=${MK3}`], "a link that fails");
    await drop();
    assert.deepEqual(await result("a file after a link that fails"), want, "a file after a link that fails");
  }
  for (const e of errors.splice(before)) assert.match(e, /status of 404/, "only the refused request is in the console");

  // Another process does not use the press that the address names, and says so.
  await evaluate(`(() => { const p = document.getElementById("process"); p.value = "gravity-sand"; p.dispatchEvent(new Event("change")); })()`);
  await drop();
  const cast = await result("a casting process");
  assert.equal(cast.search, `?press=${MK3}`);
  assert.ok(cast.status.endsWith("Checked without the press Buster Beagle MK3: a press is for injection molding only."), cast.status);

  // Back and forward in the page: the last choice stays, in the dropdown and in the address.
  await loaded(`?press=${MK3}`);
  await evaluate(`document.querySelector('a[href="#presses"]').click()`);
  await click("tormach");
  const step = (by) => evaluate(`new Promise((done) => { addEventListener("popstate", () => setTimeout(() => done(${STATE})), { once: true }); history.go(${by}); })`);
  for (const by of [-1, 1]) {
    const at = await step(by);
    assert.deepEqual([at.press, at.chosen, at.search, at.same], ["tormach", "press-tormach", "?press=tormach", true], `history ${by}`);
  }
  await drop();
  assert.deepEqual(await result("after back and forward"), tormach, "after back and forward");
  // Back from another page: the address has the press, whether the browser kept the page or loads it anew.
  await api.send("Page.navigate", { url: "about:blank" });
  await evaluate("history.back()");
  await until((s) => s.startsWith("Ready") || s.startsWith(`${PART}: `), "back from another page");
  await mark();
  await drop();
  assert.deepEqual(await result("back from another page"), tormach, "back from another page");

  on = false;
  await api.send("Fetch.disable");
  await loaded("");
  return "the press of the address: the same result with the checker held back, for a file, a link, a failed link, a wrong press, a choice by hand, back and forward";
}
