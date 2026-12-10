// The findings list and the legend of machinability web (CamCraftLabs#268). Original code. The
// legend entries are toggle buttons with their counts; a kind that is off hides its cards and its
// face colours. Choosing a card marks its faces in yellow; choosing it again, or Clear, drops the
// mark. Up and down move between the shown cards. Text is put in the page with textContent only.

import { KINDS, buildCards, counts, faceKinds, firstCard, step } from "./list.js";

export const SEVERITY = { unsafe: "Unsafe", will_fail: "Cannot be made as designed", costly: "Costly", note: "Note" };
const LEGEND = { unsafe: "unsafe", will_fail: "cannot be made as designed", costly: "costly", note: "note" };

function el(tag, className, text) {
  const e = document.createElement(tag);
  if (className) e.className = className;
  if (text !== undefined && text !== null) e.textContent = text;
  return e;
}

// The text of a card: from its first finding (a group shares its rule, reason, source and fixes).
function cardBody(li, card) {
  const f = card.first;
  const head = el("div", "head");
  head.append(el("span", "sev", SEVERITY[card.kind] ?? card.kind), el("span", "rule", f.rule_id));
  if (card.places.length > 1) head.append(el("span", "count", `${card.places.length} places`));
  li.append(head, el("p", "what", f.what));
  if (card.places.length === 1 && f.location?.detail) li.append(el("p", "where", `Where: ${f.location.detail}`));
  li.append(el("p", "why", `Why it matters: ${f.why.text}`));
  if (f.why.measured) li.append(el("p", "measure", `Measured ${f.why.measured}; limit ${f.why.limit ?? "-"}.`));
  if (f.why.source?.document) li.append(el("p", "cite", `Source: ${f.why.source.document}.`));
  for (const s of f.suggestions ?? []) li.append(el("p", "fix", `Fix: ${s.fix} (${s.trade_off})`));
  if (f.no_safe_suggestion) li.append(el("p", "fix", `No safe fix: ${f.no_safe_suggestion}`));
  if (card.faces.length === 0) li.append(el("p", "where", "This finding is about the whole part; it marks no face."));
}

// ui: {list, legend, all, clear, pane} elements (pane: the sticky 3D view block); view: the 3D view or null (no WebGL).
// extra(card, findings): an element to add at the end of a card (the "Apply fix" buttons), or null.
export function createFindings(ui, view, extra = () => null) {
  let findings = [];
  let cards = [];
  let items = []; // the <li> of each card
  let chosen = -1; // the chosen card
  const shown = new Set(KINDS);
  const buttons = new Map();

  for (const kind of KINDS) {
    const b = el("button", `kind ${kind}`);
    b.type = "button";
    b.dataset.kind = kind;
    b.addEventListener("click", () => toggle(kind));
    buttons.set(kind, b);
  }
  ui.legend.prepend(...buttons.values());
  ui.all.addEventListener("click", () => {
    for (const k of KINDS) shown.add(k);
    refresh();
  });
  ui.clear.addEventListener("click", () => choose(-1));
  ui.list.addEventListener("keydown", (e) => {
    if (e.key !== "ArrowDown" && e.key !== "ArrowUp") return;
    e.preventDefault();
    const next = step(cards, shown, chosen, e.key === "ArrowDown" ? 1 : -1);
    if (next >= 0) choose(next, { focus: true });
  });

  function mark(faces) {
    view?.highlight(faces);
    ui.list.dataset.marked = String(faces?.length ?? 0);
  }

  // Chooses card i (-1: none). Choosing the chosen card again drops the mark, unless `keep`.
  function choose(i, { focus = false, keep = focus } = {}) {
    if (i === chosen && !keep) i = -1;
    items[chosen]?.classList.remove("chosen");
    items[chosen]?.removeAttribute("aria-current");
    for (const p of ui.list.querySelectorAll(".place.chosen")) p.classList.remove("chosen");
    chosen = i;
    ui.clear.disabled = i < 0;
    if (i < 0) return mark(null);
    const li = items[i];
    li.classList.add("chosen");
    li.setAttribute("aria-current", "true");
    if (focus) {
      li.focus({ preventScroll: true });
      reveal(li);
    }
    mark(cards[i].faces);
  }

  // Scrolls a card chosen by key so that its top shows: at the top of the list when the list scrolls
  // on its own (wide screen), else just under the sticky 3D view (phone). A click needs no scroll.
  function reveal(li) {
    const top = li.getBoundingClientRect().top;
    if (getComputedStyle(ui.list).overflowY === "auto") {
      ui.list.scrollTop += top - ui.list.getBoundingClientRect().top - 4;
    } else {
      const below = ui.pane ? ui.pane.getBoundingClientRect().bottom : 0;
      window.scrollBy(0, top - below - 8);
    }
  }

  function choosePlace(i, place, button) {
    choose(i, { keep: true });
    button.classList.add("chosen");
    mark(place.faces);
  }

  function render(card, i) {
    const li = el("li", `finding ${card.kind}`);
    li.tabIndex = 0;
    li.dataset.kind = card.kind;
    // The first card of a rule is the target of its link in the score table (CamCraftLabs#282).
    if (firstCard(cards, card.first.rule_id) === i) li.id = ruleAnchor(card.first.rule_id);
    cardBody(li, card);
    if (card.places.length > 1) {
      // The places of a group, collapsed: each one marks its own faces.
      const det = el("details", "places");
      det.append(el("summary", "", `The ${card.places.length} places`));
      const ol = el("ol");
      for (const place of card.places) {
        const b = el("button", "place", findings[place.index]?.location?.detail || `Place ${place.index + 1}`);
        b.type = "button";
        b.addEventListener("click", (e) => {
          e.stopPropagation();
          choosePlace(i, place, b);
        });
        const item = el("li");
        item.append(b);
        ol.append(item);
      }
      det.append(ol);
      det.addEventListener("click", (e) => e.stopPropagation());
      li.append(det);
    }
    const more = extra(card, findings);
    if (more) li.append(more);
    li.addEventListener("click", () => choose(i));
    li.addEventListener("keydown", (e) => {
      if (e.target !== li || (e.key !== "Enter" && e.key !== " ")) return;
      e.preventDefault();
      choose(i);
    });
    return li;
  }

  function toggle(kind) {
    if (shown.has(kind)) shown.delete(kind);
    else shown.add(kind);
    refresh();
  }

  // Applies the filter to the legend, the cards and the face colours.
  function refresh() {
    const n = counts(cards);
    for (const [kind, b] of buttons) {
      b.replaceChildren(el("span", `sw ${kind}`), `${LEGEND[kind]} (${n[kind]})`);
      b.setAttribute("aria-pressed", String(shown.has(kind)));
      b.classList.toggle("empty", n[kind] === 0);
      b.disabled = n[kind] === 0;
    }
    ui.all.disabled = KINDS.every((k) => shown.has(k));
    items.forEach((li, i) => (li.hidden = !shown.has(cards[i].kind)));
    ui.list.dataset.visible = String(items.filter((li) => !li.hidden).length);
    view?.setKinds(faceKinds(cards, shown));
    if (chosen >= 0 && !shown.has(cards[chosen].kind)) choose(-1);
  }

  // Shows the findings of a new analysis (marks: the faces of each finding, same order).
  function show(list, marks) {
    findings = list;
    cards = buildCards(list, marks);
    items = cards.map(render);
    chosen = -1;
    ui.list.replaceChildren(...items);
    if (cards.length === 0) ui.list.append(el("li", "none", "No findings. That is not a guarantee: see the notes below."));
    choose(-1);
    refresh();
  }

  // Chooses the first card of a rule (CamCraftLabs#282: a title in the score table): shows its kind
  // again if a filter hid it, scrolls the findings into view and marks the card's faces. False
  // when no card has the rule.
  function chooseRule(rule) {
    const i = firstCard(cards, rule);
    if (i < 0) return false;
    if (!shown.has(cards[i].kind)) {
      shown.add(cards[i].kind);
      refresh();
    }
    ui.list.closest(".workspace")?.scrollIntoView({ block: "start" });
    choose(i, { focus: true });
    return true;
  }

  return { show, chooseRule };
}

// The id of the first card of a rule, the target of the score table's link.
export const ruleAnchor = (rule) => `rule-${rule}`;
