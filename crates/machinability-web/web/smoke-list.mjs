// Headless-browser checks of the findings list and the layout (CamCraftLabs#268), run by smoke.mjs
// on the loaded example part: the legend filters change the shown cards and the coloured faces,
// Clear and choosing again drop the mark, up/down move between findings, and the 3D view stays in
// the viewport while the list scrolls (wide and narrow screens). Original code on the DevTools
// protocol. `evaluate(expression)` runs in the page; `api.send` sends a DevTools command.

import assert from "node:assert/strict";

const sleep = (ms) => new Promise((done) => setTimeout(done, ms));

// What the page shows now: the cards in view, the faces marked yellow and coloured by kind, the
// legend and the chosen card.
const STATE = `(() => {
  const c = document.getElementById("view");
  const cards = [...document.querySelectorAll("#findings > li.finding")];
  return {
    visible: cards.filter((li) => !li.hidden).length,
    selected: Number(c.dataset.selected),
    coloured: Number(c.dataset.coloured),
    kinds: (c.dataset.kinds ?? "").split(" ").filter(Boolean),
    chosen: cards.findIndex((li) => li.classList.contains("chosen")),
    legend: [...document.querySelectorAll("#legend button.kind")].map((b) => ({
      kind: b.dataset.kind, text: b.textContent, on: b.getAttribute("aria-pressed") === "true", disabled: b.disabled,
    })),
  };
})()`;
const click = (selector) => `document.querySelector(${JSON.stringify(selector)}).click()`;
const key = (k) =>
  `document.querySelector("#findings").dispatchEvent(new KeyboardEvent("keydown", { key: "${k}", bubbles: true }))`;

// The legend filters, the highlight with Clear, and the up/down keys. Starts with the first finding
// chosen; ends with none chosen and every kind shown.
export async function checkList(evaluate) {
  const state = () => evaluate(STATE);
  const s0 = await state();
  assert.equal(s0.chosen, 0, "the first finding is chosen");
  assert.ok(s0.coloured > 0, `the other findings keep their colours while one is chosen: ${JSON.stringify(s0)}`);
  // Choosing it again drops the mark; Clear drops it too.
  await evaluate(click("#findings > li"));
  assert.deepEqual([(await state()).selected, (await state()).chosen], [0, -1], "choosing again drops the mark");
  await evaluate(click("#findings > li"));
  assert.ok((await state()).selected > 0);
  await evaluate(click("#clear"));
  assert.deepEqual([(await state()).selected, (await state()).chosen], [0, -1], "Clear drops the mark");
  const all = await state();
  const total = all.visible;

  // Each legend entry has its count; an entry with no finding is greyed (disabled).
  let sum = 0;
  for (const e of all.legend) {
    const n = Number(/\((\d+)\)$/.exec(e.text)?.[1]);
    assert.ok(Number.isInteger(n), `legend entry with a count: ${e.text}`);
    assert.equal(e.disabled, n === 0, `${e.kind}: greyed when its count is 0`);
    assert.ok(e.on, `${e.kind} is on at the start`);
    sum += n;
    e.n = n;
  }
  assert.equal(sum, total, "the legend counts add up to the cards");
  const used = all.legend.filter((e) => e.n > 0);
  assert.ok(used.length > 0);

  // A kind toggled off hides its cards and its face colours; toggled on again, they come back.
  for (const e of used) {
    await evaluate(click(`#legend button[data-kind="${e.kind}"]`));
    const off = await state();
    assert.equal(off.visible, total - e.n, `${e.kind} off hides its ${e.n} card(s)`);
    assert.equal(off.legend.find((x) => x.kind === e.kind).on, false);
    assert.ok(all.kinds.includes(e.kind), `${e.kind} colours faces while on: ${all.kinds}`);
    assert.ok(!off.kinds.includes(e.kind), `${e.kind} off drops its face colours: ${off.kinds}`);
    if (used.length === 1) assert.equal(off.coloured, 0, "no colour is left with the only kind off");
    else assert.ok(off.coloured <= all.coloured, `${e.kind} off: ${off.coloured} of ${all.coloured} faces coloured`);
    await evaluate(click(`#legend button[data-kind="${e.kind}"]`));
    const on = await state();
    assert.deepEqual([on.visible, on.coloured, on.kinds], [total, all.coloured, all.kinds]);
  }
  // Every kind off: no card and no colour; "All" turns every kind back on.
  for (const e of used) await evaluate(click(`#legend button[data-kind="${e.kind}"]`));
  const none = await state();
  assert.deepEqual([none.visible, none.coloured], [0, 0], "every kind off");
  await evaluate(click("#all"));
  const back = await state();
  assert.deepEqual([back.visible, back.coloured], [total, all.coloured], "All shows every kind again");
  assert.ok(back.legend.every((e) => e.on));

  // A chosen card whose kind goes off loses its mark.
  await evaluate(click("#findings > li"));
  const kind0 = await evaluate(`document.querySelector("#findings > li").dataset.kind`);
  await evaluate(click(`#legend button[data-kind="${kind0}"]`));
  assert.deepEqual([(await state()).selected, (await state()).chosen], [0, -1], "a hidden card loses its mark");
  await evaluate(click("#all"));

  // Up and down move between the findings and update the view. Repeated findings are one card
  // (CamCraftLabs#263), so the number of cards depends on the part: the steps use `total`, and
  // down stops at the last card.
  await evaluate(key("ArrowDown"));
  const k1 = await state();
  assert.equal(k1.chosen, 0, "down from nothing chooses the first finding");
  assert.ok(k1.selected > 0);
  for (let i = 0; i < total; i++) await evaluate(key("ArrowDown"));
  assert.equal((await state()).chosen, total - 1, "down moves on and stops at the last card");
  await evaluate(key("ArrowUp"));
  const back1 = Math.max(0, total - 2);
  const k2 = await state();
  assert.equal(k2.chosen, back1, "up moves back");
  assert.equal(await evaluate(`document.activeElement === document.querySelectorAll("#findings > li")[${back1}]`), true, "focus follows");
  await evaluate(click("#clear"));
  return total;
}

// The 3D view stays in the viewport while the findings list scrolls: on a wide screen beside the
// list, which scrolls on its own; on a phone at the top, smaller, with the list under it.
export async function checkLayout(api, evaluate) {
  const at = (width, height) =>
    api.send("Emulation.setDeviceMetricsOverride", { width, height, deviceScaleFactor: 1, mobile: false });
  // Brings the list into view, notes where the view is, then chooses the last finding by key (up
  // from no finding; the list or the page scrolls to it) and notes where both are.
  const LAST = `(() => {
    document.getElementById("clear").click();
    document.getElementById("workspace").scrollIntoView();
    const view = document.getElementById("view");
    const before = view.getBoundingClientRect();
    const list = document.getElementById("findings");
    const cards = list.querySelectorAll(":scope > li");
    list.dispatchEvent(new KeyboardEvent("keydown", { key: "ArrowUp", bubbles: true }));
    const v = view.getBoundingClientRect();
    const l = cards[cards.length - 1].getBoundingClientRect();
    return { view: [v.top, v.bottom, v.left, v.right], before: [before.top, before.bottom], last: [l.top, l.bottom, l.left],
      listScrolled: list.scrollTop, pageScrolled: scrollY, listScrolls: getComputedStyle(list).overflowY,
      selected: Number(view.dataset.selected), paneBottom: document.getElementById("pane-top").getBoundingClientRect().bottom,
      height: innerHeight, width: innerWidth };
  })()`;
  const inView = (r) => r.view[0] >= 0 && r.view[1] <= r.height && r.view[1] - r.view[0] > 100;

  await at(1280, 800);
  await sleep(300);
  const wide = await evaluate(LAST);
  assert.ok(inView(wide), `wide: the view stays in the viewport: ${JSON.stringify(wide)}`);
  assert.equal(wide.listScrolls, "auto", "wide: the list scrolls on its own");
  assert.ok(wide.listScrolled > 0, `wide: the list scrolled to the last finding: ${JSON.stringify(wide)}`);
  // Within 1 px: the page may round the sticky position to a sub-pixel step.
  assert.ok(
    wide.view.slice(0, 2).every((y, i) => Math.abs(y - wide.before[i]) < 1),
    `wide: the view did not move while the list scrolled: ${JSON.stringify(wide)}`,
  );
  assert.ok(wide.last[2] > wide.view[3], "wide: the list is beside the view");
  // A card can be taller than the screen: its top (rule and what) must show.
  assert.ok(wide.last[0] >= 0 && wide.last[0] < wide.height - 100, `wide: the top of the chosen finding is in view: ${JSON.stringify(wide)}`);
  assert.ok(wide.selected > 0, "wide: its faces are marked");

  await at(390, 800);
  await sleep(300);
  const narrow = await evaluate(LAST);
  assert.ok(inView(narrow), `narrow: the view sticks to the top: ${JSON.stringify(narrow)}`);
  assert.ok(narrow.pageScrolled > 0, "narrow: the page scrolled to the last finding");
  assert.ok(narrow.view[1] - narrow.view[0] < wide.view[1] - wide.view[0], "narrow: the view is smaller");
  assert.ok(
    narrow.last[0] >= narrow.paneBottom - 1 && narrow.last[0] < narrow.height - 50,
    `narrow: the top of the chosen finding shows under the view: ${JSON.stringify(narrow)}`,
  );
  assert.equal(narrow.listScrolls, "visible", "narrow: the page scrolls the list");
  await api.send("Emulation.clearDeviceMetricsOverride");
  await evaluate(click("#clear"));
  await sleep(200);
  return { wide: wide.view[1] - wide.view[0], narrow: narrow.view[1] - narrow.view[0] };
}
