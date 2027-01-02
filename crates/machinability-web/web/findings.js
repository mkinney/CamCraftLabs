// The findings list and the legend of machinability web (CamCraftLabs#268). Original code. The
// legend entries are toggle buttons with their counts; a kind that is off hides its cards and its
// face colours. Choosing a card marks its faces in yellow; choosing it again, or Clear, drops the
// mark. Up and down move between the shown cards. Text is put in the page with textContent only.

import { textDir } from "./bidi.js";
import { mark as english, rich, t, tn } from "./i18n.js";
import { KINDS, buildCards, cardWhat, counts, faceKinds, firstCard, listed, placeText, placesText, step } from "./list.js";
import { sketchText } from "./sketch-text.js";

export const SEVERITY = { unsafe: english("Unsafe"), will_fail: english("Cannot be made as designed"), costly: english("Costly"), note: english("Note") };
const LEGEND = { unsafe: english("unsafe"), will_fail: english("cannot be made as designed"), costly: english("costly"), note: english("note") };

function el(tag, className, text) {
  const e = document.createElement(tag);
  if (className) e.className = className;
  if (text !== undefined && text !== null) e.textContent = text;
  return e;
}

// A text of the checker beside a label: <bdi> with the direction of the text, so "-3 mm" keeps its
// order in a right-to-left list (CamCraftLabs#1106).
function said(text) {
  const e = el("bdi", "", text);
  e.dir = textDir(text ?? "");
  return e;
}

// A picture that the analysis drew (our own SVG, CamCraftLabs#269), put in the page as inline SVG
// so that the page style can theme its colours (CamCraftLabs#270). It is parsed as XML, not as
// HTML, and only drawing elements and attributes are kept: no script, no event handler, no link,
// no style and no outside resource.
// An element in the SVG namespace is an SVGElement, also in a parsed XML document.
const SVG_TAGS = new Set(["svg", "title", "desc", "g", "rect", "path", "polygon", "polyline", "line", "circle", "ellipse", "text", "tspan"]);
const SVG_ATTRS = /^(xmlns|viewBox|width|height|role|aria-label|class|x|y|x1|y1|x2|y2|cx|cy|r|rx|ry|d|points|transform|fill|stroke|stroke-width|stroke-dasharray|stroke-linecap|stroke-linejoin|opacity|fill-opacity|stroke-opacity|font-family|font-size|font-weight|font-style|text-anchor|dominant-baseline)$/;

export function inlineSvg(source, doc = document) {
  const parsed = new DOMParser().parseFromString(source, "image/svg+xml");
  const root = parsed.documentElement;
  if (!(root instanceof SVGElement) || root.localName !== "svg") return null;
  for (const e of [root, ...root.querySelectorAll("*")]) {
    if (!(e instanceof SVGElement) || !SVG_TAGS.has(e.localName)) {
      e.remove();
      continue;
    }
    for (const a of [...e.attributes]) if (a.namespaceURI || !SVG_ATTRS.test(a.name)) e.removeAttribute(a.name);
  }
  return doc.importNode(root, true);
}

// "<strong>Label:</strong> text": the labels are bold, the text after them is not.
function labelled(className, name, words) {
  const p = el("p", className);
  p.append(el("strong", "", name), " ", said(words));
  return p;
}

// One source per line. Its web address is a link that opens in a new tab; a book stays text.
function sourceLine(s) {
  const li = el("li", "", s.before);
  if (s.url) {
    let web = false;
    try {
      web = ["https:", "http:"].includes(new URL(s.url).protocol);
    } catch {
      web = false;
    }
    if (web) {
      const a = el("a", "", s.url);
      a.href = s.url;
      a.target = "_blank";
      a.rel = "noopener";
      li.append(a);
    } else li.append(s.url);
  }
  li.append(s.after);
  return li;
}

function picture(className, svg, alt) {
  const pic = inlineSvg(svg);
  if (!pic) return null;
  pic.setAttribute("class", className);
  pic.setAttribute("role", "img");
  pic.setAttribute("aria-label", alt);
  return pic;
}

// The text of a card, from its first finding (a group shares its rule, reason, source and fixes;
// it says its title and its count, not the place of its first finding),
// in the order of CamCraftLabs#269: the title in bold, the close-up of the part and the sketch of
// the rule, Where, Measured, Why it matters, the fixes with their trade-offs, the sources last.
// look: the analysis's card of the first finding ({title, rest, sources, closeup, sketch}) or
// undefined; select(): chooses this card in the 3D view.
export function cardBody(li, card, look, select) {
  const f = card.first;
  const n = card.places.length;
  const head = el("div", "head");
  head.append(el("span", "sev", SEVERITY[card.kind] ? t(SEVERITY[card.kind]) : card.kind), el("span", "rule", f.rule_id));
  if (n > 1) head.append(el("span", "count", placesText(n)));
  const what = el("p", "what title");
  // A group (CamCraftLabs#263): "<title>: <n> places", as cardWhat says it.
  const rest = n > 1 ? el("span", "", placesText(n)) : look?.rest && said(look.rest);
  const title = el("strong", "", look?.title ?? (n > 1 ? cardWhat(card) : f.what));
  what.append(...(look && rest ? rich("<1/>: <2/>", [title, rest]) : [title]));
  li.append(head, what);
  const pics = el("div", "pics");
  if (look?.closeup) {
    const alt = card.faces.length ? t("Close-up of the part with the faces of this finding highlighted") : t("The whole part (this finding marks no face)");
    const pic = picture("closeup", look.closeup, alt);
    if (pic) {
      const tip = document.createElementNS(pic.namespaceURI, "title");
      tip.textContent = t("Show this finding in the 3D view");
      pic.prepend(tip);
      pic.addEventListener("click", (e) => {
        e.stopPropagation();
        select();
      });
      pics.append(pic);
    }
  }
  const sketch = look?.sketch ? picture("sketch", look.sketch, t("Sketch of the problem ({title})", { title: look.title })) : null;
  if (sketch) pics.append(sketchText(sketch));
  if (pics.childElementCount) li.append(pics);
  if (n === 1 && f.location?.detail) li.append(labelled("where", t("Where:"), f.location.detail));
  if (f.why.measured) {
    const measure = el("p", "measure");
    measure.append(el("strong", "", t("Measured:")), " ", ...rich("<1/>; limit <2/>", [said(f.why.measured), said(f.why.limit ?? "-")]));
    li.append(measure);
  }
  li.append(labelled("why", t("Why it matters:"), f.why.text));
  const fixes = el("div", "fix-list");
  if ((f.suggestions ?? []).length) {
    const head = el("p");
    head.append(el("strong", "", t("Fix:")));
    const list = el("ul", "fix");
    for (const s of f.suggestions) {
      const item = el("li", "", s.fix);
      const trade = el("span", "trade");
      trade.append(...rich("Trade-off: <1/>", [said(s.trade_off)]));
      item.append(trade);
      list.append(item);
    }
    fixes.append(head, list);
  } else if (f.no_safe_suggestion) {
    const none = el("p");
    none.append(el("strong", "", t("Fix:")), " ", ...rich("no safe fix: <1/>", [said(f.no_safe_suggestion)]));
    fixes.append(none);
  }
  li.append(fixes);
  const sources = look?.sources ?? [];
  if (sources.length) {
    const box = el("details", "sources");
    const summary = el("summary");
    summary.append(...rich("<1>Sources</1> ({n})", [el("strong")], { n: sources.length }));
    const list = el("ol"); // the titles of the sources are English in each language
    list.lang = "en";
    list.dir = "ltr";
    list.append(...sources.map(sourceLine));
    box.append(summary, list);
    box.addEventListener("click", (e) => e.stopPropagation());
    li.append(box);
  }
  const box = { "MACH-TRAVEL": english("This finding is about the whole part; it marks the Envelope box in the 3D view."), "MACH-STOCK": english("This finding is about the whole part; it marks the Stock box in the 3D view.") }[f.rule_id];
  if (card.faces.length === 0) li.append(el("p", "where", t(box ?? english("This finding is about the whole part; it marks no face."))));
}

// ui: {list, legend, all, clear, pane} elements (pane: the sticky 3D view block); view: the 3D view or null (no WebGL).
// extra(card, findings): an element to add at the end of a card (the "Apply fix" buttons), or null.
// written(): after each new list, for what else stands in it (app.js: the outcome of a fix).
export function createFindings(ui, view, extra = () => null, written = () => {}) {
  let findings = [];
  let looks = []; // the analysis's card of each finding (pictures, title, sources)
  let cards = [];
  let items = []; // the <li> of each card
  let chosen = -1; // the chosen card
  let chosenPlace = null; // the finding number of the chosen place of that card, or null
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

  // rule: the rule of the chosen card; the view marks the Envelope box for MACH-TRAVEL (boxes.js).
  function mark(faces, rule = null) {
    view?.highlight(faces, rule);
    ui.list.dataset.marked = String(faces?.length ?? 0);
  }

  // Chooses card i (-1: none). Choosing the chosen card again drops the mark, unless `keep`.
  function choose(i, { focus = false, keep = focus } = {}) {
    if (i === chosen && !keep) i = -1;
    items[chosen]?.classList.remove("chosen");
    items[chosen]?.removeAttribute("aria-current");
    for (const p of ui.list.querySelectorAll(".place.chosen")) p.classList.remove("chosen");
    chosen = i;
    chosenPlace = null;
    ui.clear.disabled = i < 0;
    if (i < 0) return mark(null);
    const li = items[i];
    li.classList.add("chosen");
    li.setAttribute("aria-current", "true");
    if (focus) {
      li.focus({ preventScroll: true });
      reveal(li);
    }
    mark(cards[i].faces, cards[i].first.rule_id);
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
    chosenPlace = place.index;
    mark(place.faces, cards[i].first.rule_id);
  }

  function render(card, i) {
    const li = el("li", `finding ${card.kind}`);
    li.tabIndex = 0;
    li.dataset.kind = card.kind;
    li.dataset.places = String(card.places.length);
    // The first card of a rule is the target of its link in the score table (CamCraftLabs#282).
    if (firstCard(cards, card.first.rule_id) === i) li.id = ruleAnchor(card.first.rule_id);
    cardBody(li, card, looks[card.places[0]?.index], () => choose(i, { keep: true }));
    if (card.places.length > 1) {
      // The places of a group, collapsed: each one marks its own faces.
      const det = el("details", "places");
      det.append(el("summary", "", tn(card.places.length, "The {n} place", "The {n} places")));
      const ol = el("ol");
      for (const place of card.places) {
        const f = findings[place.index];
        const where = f && placeText(f);
        const b = el("button", "place", where || t("Place {n}", { n: place.index + 1 }));
        b.type = "button";
        b.dataset.index = String(place.index);
        if (where) b.dir = textDir(where);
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
    // The sources stay the last part of the card (CamCraftLabs#269).
    const sources = li.querySelector(":scope > details.sources");
    if (sources) li.append(sources);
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
      b.replaceChildren(el("span", `sw ${kind}`), `${t(LEGEND[kind])} (${n[kind]})`);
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

  // Shows the findings of a new analysis (marks: the faces of each finding, same order; cards: the
  // analysis's card of each finding, same order, with its pictures and sources). empty: the item
  // shown when there are no findings (app.js: the analysis summary, CamCraftLabs#261).
  // gone: the findings that are not listed (rotate.js, CamCraftLabs#1642).
  // same: the findings on the page in another language: the chosen one stays chosen, as it does when only
  // `gone` changes (CamCraftLabs#1692).
  function show(list, marks, cardsOfFindings = [], empty = null, gone = [], same = false) {
    const was = (same || list === findings) && chosen >= 0 ? { first: cards[chosen].places[0].index, place: chosenPlace } : null;
    findings = list;
    looks = cardsOfFindings;
    cards = listed(buildCards(list, marks), gone);
    items = cards.map(render);
    chosen = -1;
    ui.list.replaceChildren(...items);
    if (list.length === 0 && empty) ui.list.append(empty); // not when only `gone` empties the list
    if (!was || !chooseAgain(was)) choose(-1);
    refresh();
    written();
  }

  // Chooses what was chosen before the list was written anew, by the number of its finding. False when it is
  // not listed now.
  function chooseAgain({ first, place }) {
    const i = cards.findIndex((c) => c.places[0].index === first);
    if (i < 0) return false;
    const at = cards[i].places.find((p) => p.index === place);
    const button = at && items[i].querySelector(`.place[data-index="${place}"]`);
    if (button) {
      button.closest("details").open = true;
      choosePlace(i, at, button);
    } else choose(i);
    return true;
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
