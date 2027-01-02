// The labels of a sketch in the chosen language (CamCraftLabs#1676). Original code. The sketches
// (data/*/pictures) are drawn around short English labels, and a longer word would run over the lines. So in
// another language each label becomes a number, and the words stand in a list under the sketch.
// scripts/page-text/find_texts.py finds the labels by the same rule.

import { isEnglish, t } from "./i18n.js";

// The <text> elements as labels: lines under each other at one place are one label.
export function labels(texts) {
  const groups = [];
  let before = null;
  for (const e of texts) {
    const at = [Number(e.getAttribute("x")), Number(e.getAttribute("y"))];
    if (before && before[0] === at[0] && at[1] > before[1] && at[1] - before[1] <= 20) groups.at(-1).push(e);
    else groups.push([e]);
    before = at;
  }
  return groups.map((lines) => ({ lines, text: lines.map((e) => e.textContent).join(" ") })).filter((g) => /[a-z]{2}/i.test(g.text));
}

// `svg`: a sketch, in the page's own elements. Gives what stands in the card for it.
export function sketchText(svg) {
  if (isEnglish()) return svg;
  const title = svg.querySelector("title");
  if (title) title.textContent = svg.getAttribute("aria-label");
  const list = document.createElement("ol");
  for (const { lines, text } of labels(svg.querySelectorAll("text"))) {
    const li = document.createElement("li");
    li.textContent = t(text);
    list.append(li);
    lines[0].textContent = String(list.children.length);
    lines[0].setAttribute("font-weight", "bold");
    lines[0].setAttribute("font-size", "14");
    for (const e of lines.slice(1)) e.remove();
  }
  const box = document.createElement("div");
  box.className = "sketch-words";
  box.append(svg, list);
  return box;
}
