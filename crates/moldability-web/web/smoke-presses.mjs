// Headless-browser check of the list of injection presses on the moldability page (CamCraftLabs#1672), run
// by smoke.mjs: ?press= sets the dropdown, a choice in the list does the same and names the press in the
// address, an unknown press gets a message, and the list fits a phone, a tablet and a desk in light and
// dark. Original code on the DevTools protocol.

import assert from "node:assert/strict";

const WIDTHS = [360, 768, 1280]; // CSS pixels

const STATE = `(() => {
  const row = [...document.querySelectorAll("#press-list tbody.chosen")];
  return {
    press: document.getElementById("machine").value, process: document.getElementById("process").value,
    chosen: row.map((r) => r.id), go: row.map((r) => !r.querySelector(".press-go").hidden),
    search: location.search, hash: location.hash,
    said: document.getElementById("press-said").textContent, status: document.getElementById("status").textContent,
  };
})()`;

// With every "More" open: what reaches over the edge of the page or of its own cell, and text under the
// contrast of 4.5 : 1 against its background.
const LOOK = `(() => {
  const box = document.getElementById("presses");
  for (const d of box.querySelectorAll("details")) d.open = true;
  const wide = document.documentElement.clientWidth + 1;
  const all = [...box.querySelectorAll("*")].filter((e) => !e.closest("thead"));
  const over = all.filter((e) => e.getBoundingClientRect().right > wide || (e.matches("td, th") && e.scrollWidth > e.clientWidth + 1));
  const rgb = (c) => c.match(/[\\d.]+/g).map(Number);
  const light = (c) => { const [r, g, b] = rgb(c).map((x) => (x / 255 <= 0.03928 ? x / 255 / 12.92 : ((x / 255 + 0.055) / 1.055) ** 2.4)); return 0.2126 * r + 0.7152 * g + 0.0722 * b; };
  const behind = (e) => { for (let p = e; p; p = p.parentElement) { const c = getComputedStyle(p).backgroundColor; if (rgb(c)[3] !== 0) return c; } return "rgb(255, 255, 255)"; };
  const pale = all.filter((e) => [...e.childNodes].some((n) => n.nodeType === 3 && n.data.trim())).filter((e) => {
    const [a, b] = [light(getComputedStyle(e).color), light(behind(e))].sort((x, y) => y - x);
    return (a + 0.05) / (b + 0.05) < 4.5;
  });
  const name = (e) => e.tagName + ": " + e.textContent.trim().slice(0, 50);
  return { over: over.map(name), pale: pale.map(name), page: document.documentElement.scrollWidth <= wide, cards: getComputedStyle(box.querySelector("tbody")).display === "block", dark: light(getComputedStyle(document.body).backgroundColor) < 0.2 };
})()`;

// Leaves the page at its plain address with no press. `picture(name)`: saves a screenshot, when it is given.
export async function checkPresses({ api, evaluate, until, url, picture = null }) {
  const start = async (search) => {
    await api.send("Page.navigate", { url: "about:blank" });
    await api.send("Page.navigate", { url: url + search });
    await until((s) => s.startsWith("Ready"), `the page at ${search || "its address"}`);
    return evaluate(STATE);
  };
  const theme = (value) => evaluate(`document.querySelector('#theme button[value="${value}"]').click()`);
  const click = (id) => evaluate(`(document.querySelector('a[data-press="${id}"]').click(), ${STATE})`);

  const shared = await start("?press=buster-beagle-mk3");
  assert.deepEqual([shared.press, shared.chosen, shared.go, shared.search], ["buster-beagle-mk3", ["press-buster-beagle-mk3"], [true], "?press=buster-beagle-mk3"]);
  assert.match(shared.status, /Press for the next check: Buster Beagle MK3\.$/);

  const unknown = await start("?press=no-such-press");
  assert.deepEqual([unknown.press, unknown.chosen], ["", []]);
  assert.match(unknown.said, /does not know the press "no-such-press"/);
  assert.ok(unknown.status.endsWith(unknown.said), unknown.status);

  const none = await start("");
  assert.deepEqual([none.press, none.chosen, none.search, none.said], ["", [], "", ""]);
  // A press is for injection molding, so the process follows the choice.
  await evaluate(`(() => { const p = document.getElementById("process"); p.value = "gravity-sand"; p.dispatchEvent(new Event("change")); })()`);
  const chosen = await click("tormach");
  assert.deepEqual([chosen.press, chosen.process, chosen.chosen, chosen.search], ["tormach", "injection", ["press-tormach"], "?press=tormach"]);
  assert.equal(await evaluate(`document.getElementById("machine").disabled`), false);
  const other = await click("morgan-g100t");
  assert.deepEqual([other.press, other.chosen, other.search], ["morgan-g100t", ["press-morgan-g100t"], "?press=morgan-g100t"]);

  for (const scheme of ["light", "dark"]) {
    // The page's own buttons: a theme chosen earlier (the site's top bar) wins over the system's.
    await theme(scheme);
    for (const width of WIDTHS) {
      await api.send("Emulation.setDeviceMetricsOverride", { width, height: 900, deviceScaleFactor: 1, mobile: false });
      const look = await evaluate(LOOK);
      assert.deepEqual(look, { over: [], pale: [], page: true, cards: width <= 768, dark: scheme === "dark" }, `${width} px, ${scheme}`);
      await picture?.(`${width}-${scheme}`);
    }
  }
  await api.send("Emulation.clearDeviceMetricsOverride");
  await theme("auto");

  const cleared = await evaluate(`(() => { const m = document.getElementById("machine"); m.value = ""; m.dispatchEvent(new Event("change")); return ${STATE}; })()`);
  assert.deepEqual([cleared.chosen, cleared.search, cleared.said], [[], "", ""]);
  return `the presses: chosen by address and in the list; they fit ${WIDTHS.join(", ")} px, light and dark`;
}
