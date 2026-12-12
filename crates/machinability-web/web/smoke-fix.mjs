// Smoke checks of "Apply fix" in its card for smoke.mjs (CamCraftLabs#334), in headless Chrome:
// no fix button without its finding; a card's fix with too large a radius is refused in the card,
// with the radius tried, the largest that fits and a button that tries again with it; that button
// fixes the part and a "Fixed" card with the result and the download link takes the card's place.
// The outcome box gets the focus each time. Original code on the DevTools protocol (chrome.mjs).

import assert from "node:assert/strict";

// Run in the page: what the page offers to fix now.
const OFFERED = `(() => ({
  fixShown: !document.getElementById("fix").hidden,
  buttons: [...document.querySelectorAll("#findings .fixes button")].map((b) => b.textContent),
}))()`;

// The example part has only undercuts: no Apply fix section and no fix button on any card.
export async function checkNoFixOffered(evaluate) {
  const offered = await evaluate(OFFERED);
  assert.deepEqual(offered, { fixShown: false, buttons: [] }, `no fix without a sharp corner: ${JSON.stringify(offered)}`);
}

// sharp_corner.step (4 sharp corners of a 30 x 20 mm pocket, one card) must be shown. Its 20 mm
// walls take two fillets each, so a radius under 10 mm fits: R9.95 is the largest step of the
// Corner radius field (src/fixweb.rs).
export async function checkCardFix(evaluate, until) {
  const offered = await evaluate(OFFERED);
  assert.deepEqual(offered, { fixShown: true, buttons: ["Apply fix: round these 4 corners"] }, JSON.stringify(offered));
  await evaluate(`document.getElementById("fix-radius").value = "50"; document.querySelector("#findings .fixes button").click()`);
  const no = await until((s) => s.startsWith("Cannot apply") || /-fixed\.step: /.test(s), "a fix with R50");
  assert.match(no, /^Cannot apply the fix to sharp_corner\.step: .*too short.*R50 was tried; the largest radius that fits these corners is R9\.95\. Nothing was changed\.$/);
  const refused = await evaluate(`(() => {
    const box = document.querySelector("#findings > li .fix-outcome");
    return {
      inCard: !!box && !box.hidden && box.classList.contains("refused"),
      text: box?.textContent ?? "",
      retry: box?.querySelector("button.retry")?.textContent ?? null,
      focused: document.activeElement === box,
    };
  })()`);
  assert.ok(refused.inCard && refused.focused, `the refusal is in the card and focused: ${JSON.stringify(refused)}`);
  assert.ok(refused.text.includes("R50 was tried") && refused.text.includes("Try again with R9.95"), JSON.stringify(refused));
  assert.equal(refused.retry, "Try again with R9.95");
  await evaluate(`document.querySelector("#findings > li .fix-outcome button.retry").click()`);
  const done = await until((s) => /^sharp_corner-fixed\.step: /.test(s) || s.startsWith("Cannot apply"), "the retry with R9.95");
  assert.equal(done, "sharp_corner-fixed.step: 4 corners rounded with R9.95; 4 findings gone, 0 left.");
  const card = await evaluate(`(() => {
    const li = document.querySelector("#findings > li.fixed");
    const box = li?.querySelector(".fix-outcome.done");
    const a = box?.querySelector("a.download");
    return {
      first: document.querySelector("#findings > li") === li,
      title: li?.querySelector(".title")?.textContent ?? "",
      line: box?.querySelector(".line")?.textContent ?? "",
      gone: box ? box.querySelectorAll("li.gone").length : 0,
      href: a?.getAttribute("href") ?? "", download: a?.getAttribute("download") ?? "",
      focused: !!box && document.activeElement === box,
      radius: document.getElementById("fix-radius").value,
      fixShown: !document.getElementById("fix").hidden,
    };
  })()`);
  assert.ok(card.first && card.title.startsWith("Fixed: "), `the Fixed card takes the card's place: ${JSON.stringify(card)}`);
  assert.equal(card.line, done, "the card has the Result line");
  assert.equal(card.gone, 4);
  assert.ok(card.href.startsWith("blob:") && card.download === "sharp_corner-fixed.step", JSON.stringify(card));
  assert.ok(card.focused, `the Fixed card is focused: ${JSON.stringify(card)}`);
  assert.equal(card.radius, "9.95", "the retry radius stays in the Corner radius field");
  assert.equal(card.fixShown, false, "no sharp corner is left, so the Apply fix section is gone");
  await evaluate(`document.getElementById("fix-radius").value = ""`);
  return `Apply fix in the card: R50 refused with "Try again with R9.95"; retry: ${done}`;
}
