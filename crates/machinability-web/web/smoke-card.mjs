// Headless-browser check of the first finding card of the example part (CamCraftLabs#269), run by
// smoke.mjs: bold title and labels, the close-up and the sketch as inline SVG, the fixes with their
// trade-offs, the sources last and closed, and a click on the close-up selects the finding. Moved
// out of smoke.mjs unchanged, so that file stays under 400 lines. Original code on the DevTools
// protocol.

import assert from "node:assert/strict";
import { sleep } from "./chrome.mjs";

// evaluate: runs an expression in the page and gives its value (smoke.mjs).
export async function checkCard(evaluate) {
  // The finding card (CamCraftLabs#269): bold title and labels with normal text after them, a
  // close-up and a sketch as inline SVG, fixes with their trade-offs, then the sources, closed,
  // whose web addresses are links that open in a new tab.
  await sleep(300);
  const card = await evaluate(`(() => {
    const li = document.querySelector("#findings > li");
    const fixes = li.querySelector(".fix-list");
    const sources = li.querySelector("details.sources");
    const weight = (e) => Number(getComputedStyle(e).fontWeight);
    return {
      places: Number(li.dataset.places),
      placesBeforeSources: Boolean(li.querySelector(":scope > details.places")?.compareDocumentPosition(sources) & Node.DOCUMENT_POSITION_FOLLOWING),
      what: li.querySelector(".title")?.textContent ?? "",
      title: li.querySelector(".title strong")?.textContent ?? "",
      titleWeight: weight(li.querySelector(".title strong")),
      labels: [...li.querySelectorAll("p > strong, summary > strong")].map((s) => s.textContent),
      labelWeights: [...li.querySelectorAll("p > strong, summary > strong")].map(weight),
      textWeights: [...li.querySelectorAll("p.where, p.why, p.measure")].map(weight),
      trades: [...fixes.querySelectorAll("ul.fix > li > span.trade")].length,
      fixItems: fixes.querySelectorAll("ul.fix > li").length,
      sourcesAfterFixes: Boolean(fixes.compareDocumentPosition(sources) & Node.DOCUMENT_POSITION_FOLLOWING),
      lastIsSources: [...li.children].filter((c) => c.tagName !== "P" || !c.textContent.startsWith("This finding is about")).pop() === sources,
      open: sources.open,
      summary: sources.querySelector("summary").textContent,
      lines: sources.querySelectorAll("ol > li").length,
      links: [...sources.querySelectorAll("a[href]")].map((a) => ({ href: a.getAttribute("href"), target: a.target, rel: a.rel })),
      images: [...li.querySelectorAll(".pics > *")].map((i) => ({ cls: i.getAttribute("class"), svg: i.namespaceURI === "http://www.w3.org/2000/svg", width: i.getBoundingClientRect().width, shapes: i.querySelectorAll("rect, path, polygon, circle, text").length, unsafe: i.querySelectorAll("script, foreignObject, image, a, [href], [style]").length })),
    };
  })()`);
  assert.equal(card.title, "Face that the tool cannot reach");
  assert.ok(card.titleWeight >= 600, `bold title: ${JSON.stringify(card)}`);
  for (const l of ["Why it matters:", "Fix:", "Sources"]) assert.ok(card.labels.includes(l), `label ${l}: ${card.labels}`);
  // A card of one place has its Where; a problem in several places (CamCraftLabs#263) has no
  // single Where: its title says the count, and its places come before the sources.
  if (card.places === 1) assert.ok(card.labels.includes("Where:"), `label Where:: ${card.labels}`);
  else {
    assert.ok(!card.labels.includes("Where:"), `no single Where on a group: ${card.labels}`);
    assert.equal(card.what, `${card.title}: ${card.places} places`);
    assert.ok(card.placesBeforeSources, "the places come before the sources");
  }
  assert.ok(card.labelWeights.every((w) => w >= 600), `bold labels: ${card.labelWeights}`);
  assert.ok(card.textWeights.length > 0 && card.textWeights.every((w) => w < 600), `normal text: ${card.textWeights}`);
  assert.ok(card.fixItems > 0 && card.trades === card.fixItems, "each fix has its trade-off under it");
  assert.ok(card.sourcesAfterFixes && card.lastIsSources, "the sources come after the fixes, last");
  assert.equal(card.open, false, "the sources are closed by default");
  assert.equal(card.summary, `Sources (${card.lines})`);
  assert.ok(card.links.length > 0, "a source link");
  for (const a of card.links) {
    assert.match(a.href, /^https:\/\/[^\s,]+$/);
    assert.equal(a.target, "_blank");
    assert.match(a.rel, /\bnoopener\b/);
  }
  assert.deepEqual(card.images.map((i) => i.cls), ["closeup", "sketch"]);
  assert.ok(card.images.every((i) => i.svg && i.width > 0 && i.shapes > 1 && i.unsafe === 0), `the pictures are inline SVG: ${JSON.stringify(card.images)}`);

  // Clicking the close-up selects its finding in the 3D view.
  const viaPicture = await evaluate(`(() => {
    const lis = document.querySelectorAll("#findings > li");
    // Choose another card first; with one card (equal places are one card), drop the mark.
    (lis[1] ?? document.getElementById("clear")).click();
    const before = lis[0].classList.contains("chosen");
    lis[0].querySelector("svg.closeup").dispatchEvent(new MouseEvent("click", { bubbles: true }));
    const out = { before, after: lis[0].classList.contains("chosen"), selected: Number(document.getElementById("view").dataset.selected) };
    document.getElementById("clear").click();
    return out;
  })()`);
  assert.ok(!viaPicture.before && viaPicture.after && viaPicture.selected > 0, `the close-up selects: ${JSON.stringify(viaPicture)}`);
}
