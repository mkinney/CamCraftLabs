// Headless-browser checks of CamCraftLabs#337, run by smoke.mjs: a dropped part with no findings
// shows just "No problems found.", the checks that ran in a closed list and "Not checked" linked to
// the notes, with no finding filters, list help or key lines about findings; the next part with
// findings brings them all back. Original code; Node 20 or later, no packages.

import assert from "node:assert/strict";

// What the page shows of the findings area. Run in the page.
const CLEAN_IN_PAGE = `(() => {
  const items = [...document.querySelectorAll("#findings > li")];
  const none = document.querySelector("#findings > li.none");
  const box = none?.querySelector("details.checks");
  const seen = (el) => !!el && el.checkVisibility();
  return {
    items: items.length,
    headline: none?.querySelector("p.clean")?.textContent ?? null,
    label: box?.querySelector("summary")?.textContent ?? null,
    open: box?.open ?? null,
    checks: box ? box.querySelectorAll("ul > li").length : 0,
    firstCheckShown: seen(box?.querySelector("ul > li")),
    notChecked: none?.querySelector("p.not-checked")?.textContent ?? null,
    notesLink: none?.querySelector("p.not-checked a")?.getAttribute("href") ?? null,
    legend: seen(document.getElementById("legend")),
    hint: seen(document.getElementById("list-hint")),
    keyFindingLines: [...document.querySelectorAll("#view-key li[data-findings]")].filter(seen).length,
    keyLines: [...document.querySelectorAll("#view-key li")].filter(seen).length,
  };
})()`;

const drop = async ({ evaluate, until, dropInPage, partB64 }, part) => {
  const name = `${part}.step`;
  await evaluate(`(${dropInPage})("body", ${JSON.stringify(name)}, ${JSON.stringify(await partB64(part))})`);
  return until((x) => x.startsWith(`${name}: `) || x.startsWith("Cannot check"), `drop of ${name}`);
};

// Drops the test part `clean` on the page and checks the clean result, then drops `deep_hole` and
// checks that the findings' filters, help and key lines are back. partB64(part): its STEP bytes
// in base64. Prints a line for the log.
export async function checkClean(page) {
  const { evaluate } = page;
  const s = await drop(page, "clean");
  assert.match(s, /^clean\.step: no findings /, s);
  const c = await evaluate(CLEAN_IN_PAGE);
  const all = JSON.stringify(c);
  assert.equal(c.items, 1, `one item in the list: ${all}`);
  assert.equal(c.headline, "No problems found.", `the one-line headline: ${all}`);
  assert.match(c.label ?? "", /^What was checked \(\d+ checks\)$/, all);
  assert.equal(c.label, `What was checked (${c.checks} checks)`, `the label counts the lines: ${all}`);
  assert.ok(c.checks > 10, `one line per check: ${all}`);
  assert.equal(c.open, false, `the checks are closed: ${all}`);
  assert.equal(c.firstCheckShown, false, `a closed list shows no check: ${all}`);
  assert.equal(c.notChecked, "Not checked: see the notes below.", all);
  assert.equal(c.notesLink, "#notes", all);
  assert.deepEqual([c.legend, c.hint, c.keyFindingLines], [false, false, 0], `no filters, help or key lines about findings: ${all}`);
  assert.ok(c.keyLines > 0, `the key keeps its other lines: ${all}`);
  // Opening the list shows the checks.
  const opened = await evaluate(`(() => { document.querySelector("#findings details.checks summary").click(); return document.querySelector("#findings details.checks ul > li").checkVisibility(); })()`);
  assert.equal(opened, true, "a click on the label opens the list");
  // A part with findings next: the filters, the help and the key lines are back, no clean item.
  assert.match(await drop(page, "deep_hole"), /^deep_hole\.step: \d+ problems? in /);
  const d = await evaluate(CLEAN_IN_PAGE);
  assert.equal(d.headline, null, "deep_hole after clean: no clean headline");
  assert.deepEqual([d.legend, d.hint, d.keyFindingLines], [true, true, 2], `deep_hole after clean: filters, help and key lines shown: ${JSON.stringify(d)}`);
  console.log(`clean part: "No problems found.", ${c.checks} checks in a closed list, no filters, help or key lines about findings; all back for deep_hole`);
}
