// What a person made or typed stays when the language changes (CamCraftLabs#1676), for smoke-language.mjs in
// headless Chrome: the chosen finding, a fixed part and its download link, a refused fix with its button to try
// again, the chosen file, every setting (one that is wrong too), the result with the settings that it was made
// with, and the message of a check that was refused.
// Original code on the DevTools protocol (chrome.mjs).

import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const PART = resolve(dirname(fileURLToPath(import.meta.url)), "../../../data/machinability/parts/sharp_corner.step");
// The files behind the page's own links: its content policy lets no script fetch a blob: address. Run in the page.
const WATCH = `(() => {
  window.made = new Map();
  const { createObjectURL, revokeObjectURL } = URL;
  URL.createObjectURL = (blob) => {
    const href = createObjectURL.call(URL, blob);
    window.made.set(href, blob);
    return href;
  };
  URL.revokeObjectURL = (href) => {
    window.made.delete(href);
    revokeObjectURL.call(URL, href);
  };
})()`;
const FIELDS = `[...document.querySelectorAll("main .settings input, main .settings select, main .settings textarea, #link, #fix-radius")]`;

// What is the person's own on the page, with what the changed file holds. Run in the page.
const KEPT = `(async () => {
  const link = [...document.querySelectorAll("a[download]")].find((a) => a.checkVisibility() && a.href.startsWith("blob:"));
  return {
    fields: Object.fromEntries(${FIELDS}.map((e) => [e.id, e.type === "checkbox" ? e.checked : e.value])),
    file: document.getElementById("file-name").textContent.match(/[\\w-]+\\.\\w+/g),
    rules: [...document.querySelectorAll("#findings > li")].map((li) => li.querySelector(".rule")?.textContent + " " + li.dataset.places),
    result: !document.getElementById("workspace").hidden,
    again: !document.getElementById("again").disabled,
    link: link ? { name: link.download, href: link.href, text: await window.made.get(link.href)?.text() } : null,
  };
})()`;

// Another value in every setting, as a person gives it: the last entry of each list, each box the other way,
// and a text that is no number in each text field. Run in the page.
const TYPE = `(() => {
  for (const e of ${FIELDS}) {
    if (e.disabled) continue;
    if (e.localName === "select") e.value = [...e.options].filter((o) => !o.disabled).at(-1).value;
    else if (e.type === "checkbox") e.checked = !e.checked;
    else e.value = e.type === "number" ? "7" : "x7";
    if (e.localName === "select" || e.type === "checkbox") e.dispatchEvent(new Event("change", { bubbles: true }));
  }
})()`;

const CARD = `(() => {
  const li = document.querySelector("#findings > li.fixed");
  return li && { title: li.querySelector(".title").textContent, text: li.textContent, gone: li.querySelectorAll("li.gone").length };
})()`;
const REFUSED = `(() => {
  const box = document.querySelector("#findings .fix-outcome.refused");
  return !!box?.checkVisibility() && !!box.querySelector("button.retry");
})()`;

// The chosen card and place, by their number, and the faces that they mark. Run in the page.
const CHOSEN = `(() => {
  const items = [...document.querySelectorAll("#findings > li")];
  const places = [...document.querySelectorAll("#findings .place")];
  return {
    card: items.findIndex((li) => li.classList.contains("chosen") && li.getAttribute("aria-current") === "true"),
    place: places.findIndex((b) => b.classList.contains("chosen") && b.checkVisibility()),
    faces: document.getElementById("findings").dataset.marked,
    clear: !document.getElementById("clear").disabled,
  };
})()`;

// The first card, and then the last place of a group, stay chosen in another language (CamCraftLabs#1692).
async function checkChosen({ page, evaluate, choose }) {
  for (const [pick, n] of [["#findings > li", 0], ["#findings .place", -1]]) {
    const there = await evaluate(`(() => { const e = [...document.querySelectorAll(${JSON.stringify(pick)})].at(${n}); e?.closest("details")?.setAttribute("open", ""); e?.click(); return !!e; })()`);
    if (!there) continue;
    const before = await evaluate(CHOSEN);
    assert.ok(before.card >= 0 && before.clear && Number(before.faces) > 0 && (pick.endsWith("li") || before.place >= 0), `${pick}: ${JSON.stringify(before)}`);
    for (const tag of ["de", "en"]) {
      await choose(tag);
      assert.deepEqual(await evaluate(CHOSEN), before, `${page} in ${tag}: the chosen finding stays chosen (${pick})`);
    }
    await evaluate(`document.getElementById("clear").click()`);
    await choose("de");
    assert.equal((await evaluate(CHOSEN)).card, -1, `${page}: nothing is chosen after Clear`);
    await choose("en");
  }
}

// Opens the part with four sharp corners.
async function openPart({ checked }) {
  const step = JSON.stringify(await readFile(PART, "utf8"));
  await checked(
    `const d = new DataTransfer();
     d.items.add(new File([${step}], "sharp_corner.step"));
     const f = document.getElementById("file");
     f.files = d.files;
     f.dispatchEvent(new Event("change"));`,
    "the part with sharp corners",
    false, // no way up helps a sharp corner
  );
}

// "Round all sharp inside corners" leaves none: its link is on the page, in another language too (CamCraftLabs#1692).
async function checkFixAll({ evaluate, until, checked, choose }) {
  await openPart({ checked });
  await evaluate(`document.getElementById("fix-radius").value = ""; document.getElementById("fix-all").click()`);
  await until(`document.getElementById("fix-download").checkVisibility()`, "the link of the fix of all corners");
  const { link } = await evaluate(KEPT);
  assert.ok(link?.text?.startsWith("ISO-10303-21;"), "the changed STEP of all corners");
  for (const tag of ["de", "en"]) {
    await choose(tag, false);
    assert.equal(await evaluate(`document.getElementById("fix-download").checkVisibility() && !document.getElementById("fix").checkVisibility()`), true, `the link in ${tag}`);
    assert.deepEqual((await evaluate(KEPT)).link, link, `the same changed STEP in ${tag}`);
  }
}

// The part with four sharp corners: its first fix is refused, as its radius is too large.
async function fixPart({ evaluate, until, checked, choose }) {
  await evaluate(WATCH);
  await openPart({ checked });
  await evaluate(`document.getElementById("fix-radius").value = "50"; document.querySelector("#findings .fixes button").click()`);
  await until(REFUSED, "a fix with R50 is refused");
  await choose("de", false);
  assert.equal(await evaluate(REFUSED), true, "the refused fix and its button stay in another language");
  await choose("en", false);
  await evaluate(`document.querySelector("#findings button.retry").click()`);
  await until(CARD, "the fix with the radius that fits");
}

// "Check again" with the wrong settings of TYPE is refused. The next languages say so again, also when the
// settings are right by then but not checked: Machinability keeps the result under it with the fixed part,
// Moldability has none. In English before and after, and a good check is the last.
async function checkRefused({ page, evaluate, until, checked, choose }) {
  const keeps = page === "machinability";
  const look = async () => ({
    status: await evaluate(`document.getElementById("status").textContent`),
    result: await evaluate(`!document.getElementById("workspace").hidden`),
    ...(keeps ? { link: (await evaluate(KEPT)).link, card: await evaluate(CARD) } : {}),
  });
  // Without a result nothing is listed anew: wait for the lists of the checker instead. A check that the new
  // language starts has changed the status by then.
  const turn = async (tag) => {
    if (keeps) return choose(tag, false);
    await evaluate(`(() => {
      document.getElementById("process").append(Object.assign(document.createElement("option"), { id: "old", disabled: true }));
      const l = document.getElementById("language");
      l.value = ${JSON.stringify(tag)};
      l.dispatchEvent(new Event("change"));
    })()`);
    await until(`!document.getElementById("old")`, `the lists in ${tag}`);
  };
  await evaluate(`document.getElementById("again").click()`);
  const english = await look();
  assert.match(english.status, /: give (a number|three numbers)/, "a wrong setting is refused");
  assert.equal(english.result, keeps, "the result after a refused check");
  if (keeps) assert.ok(english.link && english.card, "the fixed part stays after a refused check");
  await turn("de");
  const words = await evaluate(`fetch("page-de.json").then((r) => r.json())`);
  const german = await look();
  assert.ok(words[english.status], `a German entry for "${english.status}"`);
  assert.deepEqual([german.status, german.result, german.link], [words[english.status], keeps, english.link], `${page}: the refusal in German`);
  if (keeps) assert.ok(german.card?.gone === 4 && german.card.title !== english.card.title, `the card of the fix is in German: ${JSON.stringify(german.card)}`);
  await evaluate(`for (const e of ${FIELDS}) if (e.localName !== "select" && e.type !== "checkbox") e.value = e.type === "number" ? "1" : ""`);
  await turn("en");
  assert.deepEqual(await look(), english, `${page}: the refusal in English again, with the settings right but not checked`);
  await checked(`document.getElementById("again").click();`, "the check with the right settings", false);
  assert.match((await look()).status, / \(checked in /, `${page}: the next good check takes the refusal away`);
}

// Changes the language of `page` with a result on it, in English before and after.
export async function checkKept({ page, evaluate, until, checked, choose }) {
  const fixes = page === "machinability";
  await checkChosen({ page, evaluate, choose });
  if (fixes) await fixPart({ evaluate, until, checked, choose });
  await evaluate(TYPE);
  const before = await evaluate(KEPT);
  const card = await evaluate(CARD);
  assert.ok(before.result && before.again && before.file?.length === 1, JSON.stringify(before));
  if (fixes) assert.ok(before.link?.text?.startsWith("ISO-10303-21;") && card.gone === 4, `the fixed part: ${JSON.stringify([before.link?.name, card])}`);
  for (const tag of ["de", "ja", "ru", ...(fixes ? ["ar"] : []), "en"]) {
    await choose(tag, false);
    const now = await evaluate(KEPT);
    assert.deepEqual(now, before, `${page} in ${tag}: what the person made and typed stays`);
    const there = await evaluate(CARD);
    if (tag === "en") assert.deepEqual(there, card, "the card of the fix in English again");
    else if (fixes) assert.ok(there.gone === 4 && there.title !== card.title && !there.text.includes("Sharp inside corner"), `the card of the fix is in ${tag}: ${JSON.stringify(there)}`);
  }
  await checkRefused({ page, evaluate, until, checked, choose });
  if (fixes) await checkFixAll({ evaluate, until, checked, choose });
  return `the chosen finding, ${Object.keys(before.fields).length} settings, the file and the result stay${fixes ? ", and the fixed part with its link and a refused fix" : ""}, and so does a refused check`;
}
