// Headless-browser checks of the machine picker and the Envelope and Stock boxes (CamCraftLabs#276),
// called by smoke.mjs with its page evaluator. Original code.
// The picker: "770" lists the Tormach 770s, picking the 770MX fills its travel, None empties it.
// The boxes: a travel smaller than the part draws the envelope with the axes the part is over, the
// Envelope toggle changes the drawing, the MACH-TRAVEL finding marks the box, and the stock box
// joins it.

import assert from "node:assert/strict";

// Sets the value of a field or list and fires the event the page listens to.
const SET = `(id, value, kind) => {
  const e = document.getElementById(id);
  e.value = value;
  e.dispatchEvent(new Event(kind, { bubbles: true }));
}`;

const STATE = `(() => {
  const c = document.getElementById("view");
  const b = (id) => { const x = document.getElementById(id); return x.hidden ? "hidden" : x.getAttribute("aria-pressed"); };
  return {
    boxes: c.dataset.boxes, lines: Number(c.dataset.boxLines), over: c.dataset.boxOver, chosen: c.dataset.boxChosen,
    envelope: b("show-envelope"), stock: b("show-stock"), toolbar: !document.getElementById("view-buttons").hidden,
    labels: [...document.querySelectorAll("#box-labels .box-label")].map((x) => x.textContent),
    glError: Number(c.dataset.glError),
  };
})()`;

// evaluate(expression) -> value; until(test, what) waits for the status line; name: the part file
// that is loaded now.
export async function checkBoxes(evaluate, until, name) {
  const set = (id, value, kind) => evaluate(`(${SET})(${JSON.stringify(id)}, ${JSON.stringify(value)}, ${JSON.stringify(kind)})`);
  const picker = () =>
    evaluate(`({
      models: [...document.getElementById("machine").options].map((o) => o.value).filter(Boolean),
      travel: document.getElementById("travel").value,
      info: document.getElementById("machine-info").textContent,
    })`);

  await set("machine-find", "770", "input");
  const found = await picker();
  assert.equal(found.models.length, 7, `"770" lists the Tormach 770s: ${JSON.stringify(found)}`);
  assert.ok(found.models.every((id) => id.startsWith("tormach-") && id.includes("770")), JSON.stringify(found));
  await set("machine", "tormach-770mx", "change");
  const picked = await picker();
  assert.equal(picked.travel, "355.6, 190.5, 336.55");
  assert.match(picked.info, /355\.6 x 190\.5 x 336\.55 mm \(14 x 7\.5 x 13\.25 in\)/);
  await set("machine", "", "change");
  assert.equal((await picker()).travel, "", "None empties the travel that the pick filled");
  await set("machine-find", "", "input");

  // A travel smaller than the part: the envelope is drawn, on, with the axes the part is over.
  const check = async (what) => {
    await evaluate(`document.getElementById("status").textContent = "waiting: ${what}"`);
    await evaluate(`document.getElementById("again").click()`);
    await until((s) => s.startsWith(`${name}: `) || s.startsWith("Cannot check"), what);
    return evaluate(STATE);
  };
  await set("travel", "10, 10, 10", "input");
  const small = await check("travel 10 mm");
  assert.equal(small.boxes, "envelope", JSON.stringify(small));
  assert.equal(small.lines, 24, "12 edges");
  assert.ok(small.toolbar && small.envelope === "true" && small.stock === "hidden", JSON.stringify(small));
  assert.match(small.over, /envelope:X/, "a part larger than the travel colours the box");
  assert.ok(small.labels.some((l) => /^X 10 mm, part /.test(l)), JSON.stringify(small.labels));
  assert.equal(small.glError, 0);

  // The toggle changes the drawing (the picture and what was drawn).
  const toggle = `(() => {
    const c = document.getElementById("view");
    // Draw now (a resize draws at once), so that the picture before is in the drawing buffer.
    window.dispatchEvent(new Event("resize"));
    const before = c.toDataURL();
    document.getElementById("show-envelope").click();
    return { changed: c.toDataURL() !== before, lines: Number(c.dataset.boxLines), pressed: document.getElementById("show-envelope").getAttribute("aria-pressed") };
  })()`;
  const off = await evaluate(toggle);
  assert.deepEqual(off, { changed: true, lines: 0, pressed: "false" }, "Envelope off");
  const on = await evaluate(toggle);
  assert.deepEqual(on, { changed: true, lines: 24, pressed: "true" }, "Envelope on again");

  // The MACH-TRAVEL finding marks the box (and turns it on when it was off).
  await evaluate(`document.getElementById("show-envelope").click()`);
  const marked = await evaluate(`(() => {
    const card = [...document.querySelectorAll("#findings > li")].find((li) => li.querySelector(".rule")?.textContent === "MACH-TRAVEL");
    card.click();
    return ${STATE};
  })()`);
  assert.equal(marked.chosen, "envelope", JSON.stringify(marked));
  assert.equal(marked.envelope, "true", "choosing MACH-TRAVEL shows the envelope");

  // A travel that fits and a stock: two boxes, nothing over.
  await set("travel", "355.6, 190.5, 336.55", "input");
  await set("stock", "1000, 1000, 1000", "input");
  const both = await check("travel and stock");
  assert.deepEqual([both.boxes, both.lines, both.over], ["envelope stock", 48, ""], JSON.stringify(both));
  assert.equal(both.stock, "true");
  await set("stock", "", "input");
  await set("travel", "", "input");
  return `picker: "770" lists ${found.models.length}, 770MX fills ${picked.travel}; envelope: over ${small.over}, toggle redraws, MACH-TRAVEL marks it; with stock: ${both.boxes}`;
}
