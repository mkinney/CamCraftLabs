// A wrong setting is refused, and no result stands on the page as if it had been used (CamCraftLabs#1703), for
// smoke-language.mjs in headless Chrome: a text that is no number in a number field, typed key by key; a new
// file with a wrong setting; and a refused check with another side up, and the way back.
// Original code on the DevTools protocol (chrome.mjs).

import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { basename, dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { sleep } from "./chrome.mjs";

const PARTS = resolve(dirname(fileURLToPath(import.meta.url)), "../../../data/machinability/parts");
const SHARP = join(PARTS, "sharp_corner.step");
// A part that cannot be made from the top: the hint how to rotate it has a button.
const TURNED = join(PARTS, "loft_overhang.step");

// What stands on the page. Run in the page.
const SHOWN = `({
  status: document.getElementById("status").textContent,
  file: document.getElementById("file-name").textContent.match(/[\\w-]+\\.\\w+/g),
  result: !document.getElementById("workspace").hidden && !document.getElementById("score").hidden,
  rules: [...document.querySelectorAll("#findings > li")].map((li) => li.querySelector(".rule")?.textContent + " " + li.dataset.places),
  rotate: document.getElementById("rotate").textContent,
})`;
const set = (id, value) => `document.getElementById("${id}").value = ${JSON.stringify(value)};`;
const press = (selector) => `document.querySelector(${JSON.stringify(selector)}).click();`;

export async function checkWrong({ api, evaluate, until, checked, choose }) {
  const shown = () => evaluate(SHOWN);
  const choosePart = async (path) => {
    const step = JSON.stringify(await readFile(path, "utf8"));
    return `{ const d = new DataTransfer();
      d.items.add(new File([${step}], ${JSON.stringify(basename(path))}));
      const f = document.getElementById("file");
      f.files = d.files;
      f.dispatchEvent(new Event("change")); }`;
  };
  // Does `act` and waits for the refusal `text`. The status is emptied first: two refusals can have one text.
  const refused = async (act, text) => {
    await evaluate(`document.getElementById("status").textContent = ""; ${act}`);
    await until(`document.getElementById("status").textContent === ${JSON.stringify(text)}`, `"${text}"`);
  };
  // Key by key, as only a typed text can be wrong in a number field.
  const type = async (id, text) => {
    await evaluate(`${set(id, "")} document.getElementById("${id}").focus()`);
    for (const key of text) {
      await api.send("Input.dispatchKeyEvent", { type: "keyDown", key, text: key });
      await api.send("Input.dispatchKeyEvent", { type: "keyUp", key });
    }
    assert.deepEqual(await evaluate(`(({ value, validity }) => [value, validity.badInput])(document.getElementById("${id}"))`), ["", true], `${text} in #${id}`);
  };
  const german = async () => evaluate(`fetch("page-de.json").then((r) => r.json())`);

  await choose("en", false);
  await evaluate(["stock", "travel", "workholding", "tool-length", "fix-radius"].map((id) => set(id, "")).join(" ") + set("directions", "top"));
  await checked(await choosePart(SHARP), "the part with sharp corners", false);
  const sharp = await shown();

  // 1. A text that is no number.
  for (const [id, name] of [["tool-length", "Tool length"], ["workholding", "Vise or fixture height"]]) {
    await type(id, "1-2");
    await refused(press("#again"), `${name}: give a number in mm`);
    assert.deepEqual((await shown()).rules, sharp.rules, `${name}: the result before stays`);
    await evaluate(set(id, ""));
  }
  await type("fix-radius", "1-2");
  await refused(press("#findings .fixes button"), "Corner radius: give a number in mm");
  assert.match(await evaluate(`document.querySelector("#findings .fix-outcome.refused")?.textContent ?? ""`), /^Corner radius: give a number in mm/, "the card says it too");
  const same = await shown();
  assert.deepEqual([same.file, same.rules], [sharp.file, sharp.rules], "no fix was made");
  await evaluate(set("fix-radius", ""));
  await checked(press("#again"), "the check with the fields empty again", false);

  // 2. A new file with a wrong setting: no result, not in another language either.
  const travel = "Machine travel: give three numbers X, Y, Z in mm";
  await refused(set("travel", "356, 300") + (await choosePart(TURNED)), travel);
  const words = await german();
  for (const [tag, text] of [["en", travel], ["de", words[travel]], ["en", travel]]) {
    await evaluate(`{ const l = document.getElementById("language"); l.value = "${tag}"; l.dispatchEvent(new Event("change")); }`);
    await until(`document.getElementById("status").textContent === ${JSON.stringify(text)}`, `the refusal in ${tag}`);
    await sleep(500); // a check that the language starts would show its result by now
    const now = await shown();
    assert.deepEqual([now.status, now.file, now.result, now.rules.filter((r) => !r.startsWith("undefined"))], [text, ["loft_overhang.step"], false, []], `a new file with a wrong travel, in ${tag}`);
    await evaluate(set("travel", "")); // right by now, but not checked
  }
  await checked(press("#again"),"the new file with the travel right");

  // 3. "Check it with this side up" with a wrong stock, and then the way back: the result before stays, with
  // its side, in another language too.
  const stock = "Stock size: give three numbers X, Y, Z in mm";
  const top = await shown();
  let before = top;
  for (const side of ["top", "turned"]) {
    await refused(set("stock", "1,2") + press("#rotate button"), stock);
    assert.deepEqual(await shown(), { ...before, status: stock }, `${side}: the result before stays`);
    await choose("de");
    const now = await shown();
    assert.deepEqual([now.status, now.result, now.rules], [words[stock], true, before.rules], `${side}: the same in German`);
    assert.notEqual(now.rotate, before.rotate, `${side}: the hint is in German`);
    await choose("en");
    assert.deepEqual(await shown(), { ...before, status: stock }, `${side}: the same in English again`);
    await checked(set("stock", "") + press("#rotate button"), `${side}: the other side with the stock right`);
    const next = await shown();
    assert.notEqual(next.rotate, before.rotate, `${side}: the button turns the part`);
    before = next;
  }
  assert.deepEqual([before.rules, before.rotate], [top.rules, top.rotate], "back at the top");
  return "a text that is no number, a new file with a wrong setting and a refused side are refused";
}
