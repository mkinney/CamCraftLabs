// The outcome of "Apply fix" where its button is (CamCraftLabs#334): the box under a card's fix
// buttons, or under "Round all sharp inside corners", says that the fix runs, why it was refused
// with a button to try again with a radius that fits, and a done fix leaves a card in the list
// with the result and the download link. The page scrolls to the box and focuses it. Original
// code; text is put in the page with textContent only.

import { FIX_RULE, doneText } from "./fixtext.js";
import { live, mark, sentences, t } from "./i18n.js";
import { cardWhat, fixPicks, fixTexts } from "./list.js";

function el(tag, className, text) {
  const e = document.createElement(tag);
  if (className) e.className = className;
  if (text !== undefined && text !== null) e.textContent = text;
  return e;
}

// Findings of one rule with the same measured value and limit are one problem in many places.
const groupKey = (f) => `${f.rule_id}|${f.why.measured ?? ""}|${f.why.limit ?? ""}`;

// The "Apply fix" buttons of a card (CamCraftLabs#264), for the one rule that has a fix. `card` is a card of
// list.js (one finding, or the places of a group); findings: all findings of the part; fixes: the hole and
// radius fixes of the result (CamCraftLabs#312); apply(pick, {box, card, at}): runs the fix.
export function fixButtons(card, findings, fixes, apply) {
  const texts = fixTexts(card, fixes);
  const picks = fixPicks(card, findings, (a, b) => groupKey(a) === groupKey(b), FIX_RULE);
  // Fixes that only SolidCraft makes, as text: holes, radii (CamCraftLabs#312), corner relief (#1285).
  const more = texts.length ? fixTextBox(texts, picks.length > 0) : null;
  if (!picks.length) return more;
  // The buttons, and under them the outcome of the fix (CamCraftLabs#334).
  const wrap = el("div", "fix-card");
  const buttons = el("p", "fixes");
  const box = outcomeBox();
  for (const { text, pick } of picks) {
    const b = el("button", "", text);
    b.type = "button";
    b.dataset.pick = JSON.stringify(pick);
    b.addEventListener("click", (e) => {
      e.stopPropagation();
      const li = wrap.closest("li");
      const at = li ? [...li.parentElement.children].indexOf(li) : 0;
      apply(pick, { box, card, at });
    });
    buttons.append(b);
  }
  wrap.append(buttons, box);
  if (more) wrap.append(more);
  return wrap;
}

// The button in `list` that asks for the fix `pick`, and its outcome box: {} when its card is not in the list
// now, null for the fix of all corners, whose button is not in a card.
export function outcomeOf(list, pick) {
  if (!Object.keys(pick).length) return null;
  const button = [...list.querySelectorAll(".fixes button")].find((b) => b.dataset.pick === JSON.stringify(pick));
  return button ? { button, box: button.closest(".fix-card").querySelector(".fix-outcome") } : {};
}

// The title of a fixed card; `first`: its first finding in the language of now, as the outcome lists it.
export const titleAfter = (card, first) => cardWhat({ places: card.places, first: first ?? card.first });

// Writes the result of a fix in the "Apply fix" section: the download link `link` (to `href`, as `name`),
// the check after it and the findings gone, still there and new. r: the answer of the module. The page's
// words follow a change of the language; the checker's stay as they came. Gives the line and the summary.
export function showFixed({ link, summary, list }, r, href, name) {
  const o = r.outcome;
  link.href = href;
  link.download = name;
  live(link, () => {
    link.textContent = t("Download changed STEP ({name})", { name });
  });
  const check = () =>
    sentences(
      t("Checked again: score {before} -> {after} ({verdict}).", { before: Math.round(o.score_before), after: Math.round(o.score_after), verdict: o.verdict_after }),
      t("Volume +{grown} mm^3 in the mesh (the exact fillets add {exact} mm^3).", { grown: (o.volume_after - o.volume_before).toFixed(3), exact: o.volume_expected.toFixed(3) }),
    );
  live(summary, () => {
    summary.textContent = check();
  });
  const lines = [
    [mark("Gone: {finding}"), o.gone, "gone"],
    [mark("Still there: {finding}"), o.kept, ""],
    [mark("New: {finding}"), o.new, ""],
  ].flatMap(([text, found, cls]) =>
    found.map((l) => {
      const li = el("li", cls);
      live(li, () => {
        li.textContent = t(text, { finding: `${l.rule_id} ${l.what}` });
      });
      return li;
    }),
  );
  list.replaceChildren(...lines);
  return { line: doneText(name, o, r.analysis.report.findings.length), summary: check(), lines };
}

// An empty outcome box: a live region that can take the focus.
export function outcomeBox() {
  const box = el("div", "fix-outcome");
  box.setAttribute("role", "status");
  box.tabIndex = -1;
  box.hidden = true;
  return box;
}

// The fixes of a card that the page does not make, as text (list.js `fixTexts`): the SolidCraft
// plugin makes them as undoable edits. `rounds`: the page has a round button for this card.
export function fixTextBox(texts, rounds) {
  const box = el("div", "fix-text");
  const ul = el("ul", "fix");
  for (const text of texts) ul.append(el("li", "", text));
  const here = rounds
    ? t("The page only rounds sharp inside corners; relieve them in SolidCraft or with the command line.")
    : t("The page changes only sharp inside corners itself; change this one in SolidCraft or your CAD.");
  box.append(el("p", "", t("Apply fix in SolidCraft (the Machinability plugin's buttons for this finding):")), ul, el("p", "", here));
  return box;
}

// Shows `box`, scrolls it into the window and focuses it.
export function reveal(box) {
  box.hidden = false;
  box.scrollIntoView({ block: "nearest" });
  box.focus({ preventScroll: true });
}

export function showBusy(box, text) {
  box.className = "fix-outcome busy";
  box.replaceChildren(el("p", "", text));
  box.hidden = false;
}

// A refused fix (fixtext.js `refusal`): the reason, the next step and, when a smaller radius
// fits, "Try again with R..." that calls `retry(radius)`. `focus`: scroll to it and focus it.
export function showRefusal(box, info, retry, focus = true) {
  box.className = "fix-outcome refused";
  box.replaceChildren(el("p", "reason", info.text), el("p", "next", info.next));
  if (info.retry !== null) {
    const b = el("button", "retry", t("Try again with R{radius}", { radius: info.retry }));
    b.type = "button";
    b.addEventListener("click", (e) => {
      e.stopPropagation();
      retry(info.retry);
    });
    box.append(b);
  }
  box.hidden = false;
  if (focus) reveal(box);
}

// The card a done fix leaves in the list, in the place of the card whose button was pressed:
// "Fixed: <title>", the result line, the check after it, the findings gone, still there and new
// (`lines`: the <li> of the Apply fix section, copied) and a download link.
export function doneCard(title, line, summary, lines, href, name) {
  const li = el("li", "finding fixed");
  li.dataset.places = "0";
  const head = el("p", "what title");
  head.append(el("strong", "", t("Fixed: {title}", { title })));
  const box = el("div", "fix-outcome done");
  box.setAttribute("role", "status");
  box.tabIndex = -1;
  const ul = el("ul", "fix-lines");
  for (const l of lines) ul.append(l.cloneNode(true));
  const link = el("a", "download", t("Download changed STEP ({name})", { name }));
  link.href = href;
  link.download = name;
  const p = el("p");
  p.append(link);
  box.append(el("p", "line", line), el("p", "", summary), ul, p);
  li.append(head, box);
  return { li, box };
}
