// The score table of machinability web (CamCraftLabs#282): a severity dot, the rule title as a link
// to its first card (choosing it marks the faces in the 3D view), the rule id small and grey, the
// problems and places of CamCraftLabs#263 and the points off right-aligned, and a Total row. The
// rows come sorted from the analysis: points off, then severity. Text goes in with textContent
// only. Original code.

import { SEVERITY, ruleAnchor } from "./findings.js";
import { t } from "./i18n.js";
import { points, total } from "./list.js";

function el(tag, className, text) {
  const e = document.createElement(tag);
  if (className) e.className = className;
  if (text !== undefined && text !== null) e.textContent = text;
  return e;
}

// The score and the verdict above the table. A part with a face that could not be read has no score; the
// setups text says why. They come again when the other sides were tried (CamCraftLabs#1644).
export function showScore($, { score, verdict }) {
  $("score-value").textContent = score === null ? t("No score") : t("Score {score} of 100", { score: Math.round(score) });
  $("verdict").textContent = `(${verdict})`;
}

// table: the <table> with a tbody and a tfoot; chooseRule(rule): chooses the rule's first card,
// false when no card has it (then the link's own #anchor is followed).
export function showTable(table, deductions, chooseRule) {
  const body = table.tBodies[0];
  body.replaceChildren();
  for (const d of deductions) {
    const rule = el("td", "rule-cell");
    const link = el("a", "rule-link", d.title ?? d.rule_id);
    link.href = `#${ruleAnchor(d.rule_id)}`;
    link.dataset.rule = d.rule_id;
    link.addEventListener("click", (e) => {
      if (chooseRule(d.rule_id)) e.preventDefault();
    });
    const dot = el("span", `dot ${d.severity}`);
    dot.title = SEVERITY[d.severity] ? t(SEVERITY[d.severity]) : d.severity;
    rule.append(dot, link, " ", el("span", "rid", d.rule_id));
    const tr = el("tr");
    tr.append(rule, el("td", "num", String(d.problems)), el("td", "num", String(d.count)), el("td", "num", points(d.points)));
    body.append(tr);
  }
  const all = total(deductions);
  const tr = el("tr");
  tr.append(el("th", "", t("Total")), el("td", "num", String(all.problems)), el("td", "num", String(all.findings)), el("td", "num", all.text));
  table.tFoot.replaceChildren(tr);
  table.hidden = deductions.length === 0;
}
