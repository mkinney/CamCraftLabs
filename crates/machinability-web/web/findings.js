// The findings list and the legend of machinability web (CamCraftLabs#268). Original code. The
// legend entries are toggle buttons with their counts; a kind that is off hides its cards and its
// face colours. Choosing a card marks its faces in yellow; choosing it again, or Clear, drops the
// mark. Up and down move between the shown cards. Text is put in the page with textContent only.

import { textDir } from "./bidi.js";
import { KINDS, buildCards, cardWhat, counts, faceKinds, firstCard, listed, placeText, step } from "./list.js";

export const SEVERITY = { unsafe: "Unsafe", will_fail: "Cannot be made as designed", costly: "Costly", note: "Note" };
const LEGEND = { unsafe: "unsafe", will_fail: "cannot be made as designed", costly: "costly", note: "note" };

function el(tag, className, text) {
  const e = document.createElement(tag);
  if (className) e.className = className;
  if (text !== undefined && text !== null) e.textContent = text;
  return e;
}

// The page's own words are English while the checker's can be in another language (CamCraftLabs#1107).
function english(e) {
  e.setAttribute("lang", "en");
  e.setAttribute("dir", "ltr");
  return e;
}
const own = (text) => english(el("span", "", text));
// An English label before a text: its colon stands on the side of the text, also in a right-to-left list.
function label(tag, text) {
  const e = el(tag, "", text);
  e.lang = "en";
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
function labelled(className, name, text) {
  const p = el("p", className);
  p.append(label("strong", `${name}:`), " ", said(text));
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
  return english(pic);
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
  const kind = label("span", SEVERITY[card.kind] ?? card.kind);
  kind.className = "sev";
  head.append(kind, el("span", "rule", f.rule_id));
  if (n > 1) head.append(english(el("span", "count", `${n} places`)));
  const what = el("p", "what title");
  // A group (CamCraftLabs#263): "<title>: <n> places", as cardWhat says it.
  const rest = n > 1 ? own(`${n} places`) : look?.rest && said(look.rest);
  what.append(el("strong", "", look?.title ?? (n > 1 ? cardWhat(card) : f.what)));
  if (look && rest) what.append(": ", rest);
  li.append(head, what);
  const pics = el("div", "pics");
  if (look?.closeup) {
    const alt = card.faces.length ? "Close-up of the part with the faces of this finding highlighted" : "The whole part (this finding marks no face)";
    const pic = picture("closeup", look.closeup, alt);
    if (pic) {
      const tip = document.createElementNS(pic.namespaceURI, "title");
      tip.textContent = "Show this finding in the 3D view";
      pic.prepend(tip);
      pic.addEventListener("click", (e) => {
        e.stopPropagation();
        select();
      });
      pics.append(pic);
    }
  }
  const sketch = look?.sketch ? picture("sketch", look.sketch, `Sketch of the problem (${look.title})`) : null;
  if (sketch) pics.append(sketch);
  if (pics.childElementCount) li.append(pics);
  if (n === 1 && f.location?.detail) li.append(labelled("where", "Where", f.location.detail));
  if (f.why.measured) {
    const measure = labelled("measure", "Measured", f.why.measured);
    measure.append("; ", own("limit"), " ", said(f.why.limit ?? "-"));
    li.append(measure);
  }
  li.append(labelled("why", "Why it matters", f.why.text));
  const fixes = el("div", "fix-list");
  if ((f.suggestions ?? []).length) {
    const title = el("p");
    title.append(label("strong", "Fix:"));
    const list = el("ul", "fix");
    for (const s of f.suggestions) {
      const item = el("li", "", s.fix);
      const trade = el("span", "trade");
      trade.append(label("span", "Trade-off:"), " ", said(s.trade_off));
      item.append(trade);
      list.append(item);
    }
    fixes.append(title, list);
  } else if (f.no_safe_suggestion) {
    const none = labelled("", "Fix", "");
    none.append(label("span", "no safe fix:"), " ", said(f.no_safe_suggestion));
    fixes.append(none);
  }
  li.append(fixes);
  const sources = look?.sources ?? [];
  if (sources.length) {
    const box = english(el("details", "sources"));
    const summary = el("summary");
    summary.append(el("strong", "", "Sources"), ` (${sources.length})`);
    const list = el("ol");
    list.append(...sources.map(sourceLine));
    box.append(summary, list);
    box.addEventListener("click", (e) => e.stopPropagation());
    li.append(box);
  }
  const box = { "MACH-TRAVEL": "the Envelope box", "MACH-STOCK": "the Stock box" }[f.rule_id];
  if (card.faces.length === 0)
    li.append(english(el("p", "where", `This finding is about the whole part; it marks ${box ? `${box} in the 3D view` : "no face"}.`)));
}

// ui: {list, legend, all, clear, pane} elements (pane: the sticky 3D view block); view: the 3D view or null (no WebGL).
// extra(card, findings): an element to add at the end of a card (the "Apply fix" buttons), or null.
export function createFindings(ui, view, extra = () => null) {
  let findings = [];
  let looks = []; // the analysis's card of each finding (pictures, title, sources)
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
      det.append(english(el("summary", "", `The ${card.places.length} places`)));
      const ol = el("ol");
      for (const place of card.places) {
        const f = findings[place.index];
        const text = f && placeText(f);
        const b = text ? el("button", "place", text) : english(el("button", "place", `Place ${place.index + 1}`));
        b.type = "button";
        if (text) b.dir = textDir(text);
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

  // Shows the findings of a new analysis (marks: the faces of each finding, same order; cards: the
  // analysis's card of each finding, same order, with its pictures and sources). empty: the item
  // shown when there are no findings (app.js: the analysis summary, CamCraftLabs#261).
  // gone: the findings that are not listed (rotate.js, CamCraftLabs#1642).
  function show(list, marks, cardsOfFindings = [], empty = null, gone = []) {
    findings = list;
    looks = cardsOfFindings;
    cards = listed(buildCards(list, marks), gone);
    items = cards.map(render);
    chosen = -1;
    ui.list.replaceChildren(...items);
    if (list.length === 0 && empty) ui.list.append(empty); // not when only `gone` empties the list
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
