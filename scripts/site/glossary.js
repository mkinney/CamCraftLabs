// The glossary page (CamCraftLabs#1225): our own code. It draws the table from glossary-data.js, keeps the chosen
// languages in the address and the reader's marks in this browser, and writes the marks as text. It sends nothing:
// the reader copies the text or opens the issue form. Every text goes in with textContent, never as HTML.
// The form of a line (language | term | present word | right, or better: ... | note) is read back by
// scripts/glossary/page_feedback.py.
(() => {
  const D = window.LABS_GLOSSARY;
  const $ = (id) => document.getElementById(id);
  const SIGN = { 4: "★", 3: "●", 2: "◐", 1: "○" };
  const SURE = { 4: "checked by a native reader", 3: "book, termbase, school, maker or reviewed catalog", 2: "weak source", 1: "model only" };
  const LANGS_KEY = "labs-glossary-langs", MARKS_KEY = "labs-glossary-marks";
  // Characters of an issue link inside the address of GitHub's sign-in page, where a reader who is signed out lands: it
  // is encoded once more there, and over about 7000 GitHub gives an error or forgets the form (CamCraftLabs#1256).
  const LINK_MAX = 6600;
  const size = (url) => encodeURIComponent(url).length;
  const FORM = "https://github.com/mkinney/CamCraftLabs/issues/new?";

  function el(tag, cls, text) {
    const e = document.createElement(tag);
    if (cls) e.className = cls;
    if (text !== undefined) e.textContent = text;
    return e;
  }
  function button(text, act) {
    const b = el("button", "", text);
    b.type = "button";
    b.addEventListener("click", act);
    return b;
  }
  function read(key) {
    try {
      return JSON.parse(localStorage.getItem(key));
    } catch {
      return null; // storage off, or not ours
    }
  }
  function keep(key, value) {
    try {
      localStorage.setItem(key, JSON.stringify(value));
    } catch {
      // Not kept; it holds until the page is closed.
    }
  }
  const known = (list) => [...new Set(list)].filter((l) => Object.hasOwn(D.langs, l));
  const order = Object.keys(D.langs).sort((a, b) => D.langs[b][3] - D.langs[a][3]);

  // The languages: the address first, then the last visit, then the browser's language, then four that show the range.
  // The glossary has "no" and "zh-CN": a browser that asks for nb, nn or a plain or simplified zh gets those. One that asks
  // for Traditional Chinese does not: its plain "zh" is only the short form of "zh-TW" (CamCraftLabs#1242).
  const ALIAS = { nb: "no", nn: "no", zh: "zh-CN" };
  const TRADITIONAL = /^zh-(?:hant|tw|hk|mo)\b/i;
  function wanted(asked) {
    const skip = asked.some((l) => TRADITIONAL.test(l));
    return asked.filter((l) => !TRADITIONAL.test(l) && !(skip && l === "zh"))
      .flatMap((l) => [l, l.split("-")[0]]).map((l) => ALIAS[l] ?? l);
  }
  function firstChoice() {
    const asked = new URLSearchParams(location.search).get("lang");
    if (asked !== null) return known(asked.split(","));
    const last = read(LANGS_KEY);
    if (Array.isArray(last)) return known(last);
    const own = known(wanted(navigator.languages || []));
    return own.length ? own : known(["sv", "nl", "ro", "zh-CN"]);
  }
  let on = firstChoice();
  $("gl-search").value = (new URLSearchParams(location.search).get("q") ?? "").slice(0, 80); // a link to one word
  function address() {
    const q = $("gl-search").value.trim();
    history.replaceState(null, "", `?lang=${on.join(",")}${q ? `&q=${encodeURIComponent(q)}` : ""}${location.hash}`);
  }

  // The marks: "lang|term" -> {w: the present word, b: the better word or "" for right, n: note}
  const marks = new Map();
  const saved = read(MARKS_KEY);
  for (const [k, m] of Object.entries(saved && typeof saved === "object" ? saved : {})) {
    if (m && [m.w, m.b, m.n].every((x) => typeof x === "string") && known([k.split("|")[0]]).length) marks.set(k, m);
  }
  const clean = (s) => s.replace(/[|\s`]+/g, (x) => (x.includes("|") ? " / " : " ")).trim(); // one line, no divider

  function chips() {
    $("gl-langs").replaceChildren(...order.map((l) => {
      const [name, own, have, good, native] = D.langs[l];
      const b = button(`${name} ${Math.round((100 * good) / D.terms.length)}%`, () => {
        on = on.includes(l) ? on.filter((x) => x !== l) : [...on, l];
        b.setAttribute("aria-pressed", String(on.includes(l)));
        keep(LANGS_KEY, on);
        address();
        draw();
        refresh();
      });
      b.title = `${own}: ${have} of ${D.terms.length} terms, ${good} with a good source, ${native} checked by a native reader`;
      b.setAttribute("aria-pressed", String(on.includes(l)));
      return b;
    }));
  }

  function word(text, grade, lang) {
    const s = el("span", `g${grade}`);
    const sign = el("span", "gl-sign", SIGN[grade]);
    sign.setAttribute("aria-hidden", "true");
    const w = el("bdi", "", text);
    w.lang = lang;
    s.append(sign, w, el("span", "gl-hide", ` (${SURE[grade]})`));
    s.title = SURE[grade];
    return s;
  }

  function source(text, n) {
    const note = typeof n === "number" ? D.notes[n] : n; // a shared note has a number
    const id = text.split(" ")[0];
    const cite = Object.hasOwn(D.cites, id) ? `${D.cites[id]},${text.slice(id.length)}` : text;
    return el("p", "", note ? `${cite} - ${note}` : cite);
  }

  // One cell. Its inside is made when it is opened: a table of many languages has thousands of them.
  function cell(term, lang) {
    const key = `${lang}|${term[0]}`, list = term[2][lang] || [], top = list[0];
    const td = el("td"), box = el("details"), head = el("summary"), body = el("div");
    box.append(head, body);
    td.append(box);

    function title() {
      const m = marks.get(key);
      const none = el("span", "gl-small", "–");
      none.append(el("span", "gl-hide", " no word yet"));
      head.replaceChildren(top && top[0] ? word(top[0], top[1], lang) : none);
      const more = list.filter((w) => w[0]).length - 1;
      if (more > 0) head.append(el("span", "gl-small", ` +${more}`));
      if (m) head.append(el("span", "gl-mark", m.b ? `✎ better: ${m.b}` : `✓ right: ${m.w}`));
    }
    function mark(m) {
      if (m) marks.set(key, m);
      else marks.delete(key);
      keep(MARKS_KEY, Object.fromEntries(marks));
      title();
      inside();
      panel();
    }
    function actions(present) {
      const m = marks.get(key), mine = m && m.w === present, row = el("div", "gl-act");
      const right = button("✓ right", () => {
        mark(mine && !m.b ? null : { w: present, b: "", n: "" });
        body.querySelector(`[data-right="${list.findIndex((w) => w[0] === present)}"]`)?.focus();
      });
      right.dataset.right = list.findIndex((w) => w[0] === present);
      right.setAttribute("aria-pressed", String(Boolean(mine && !m.b)));
      right.setAttribute("aria-label", `${present} is right`);
      const edit = el("div", "gl-act");
      edit.hidden = !(mine && m.b);
      const better = button(present ? "✎ better: …" : "✎ suggest a word", () => {
        edit.hidden = !edit.hidden;
        better.setAttribute("aria-expanded", String(!edit.hidden));
        if (!edit.hidden) edit.firstChild.focus();
      });
      better.setAttribute("aria-expanded", String(!edit.hidden));
      const fields = [["Better word", "b", 120], ["Note (optional)", "n", 300]].map(([label, k, max]) => {
        const i = el("input");
        Object.assign(i, { type: "text", placeholder: label, maxLength: max, value: mine ? m[k] : "" });
        i.setAttribute("aria-label", label);
        i.addEventListener("keydown", (e) => e.key === "Enter" && !e.isComposing && save());
        return i;
      });
      function save() {
        const [b, n] = fields.map((i) => clean(i.value));
        if (b) {
          mark({ w: present, b, n });
          head.focus();
        } else fields[0].focus();
      }
      edit.append(...fields, button("Keep", save));
      if (mine && m.b) edit.append(button("Remove", () => { mark(null); head.focus(); }));
      if (present) row.append(right);
      row.append(better);
      const all = el("div");
      all.append(row, edit);
      return all;
    }
    function inside() {
      const parts = list.map(([text, grade, sources]) => {
        const p = el("div", "gl-word");
        if (text) p.append(word(text, grade, lang));
        p.append(...sources.map(([s, n]) => source(s, n)));
        if (text) p.append(actions(text));
        return p;
      });
      if (!top || !top[0]) parts.push(actions(""));
      const say = el("p", "", "Opens a form on GitHub. This page sends nothing.");
      say.prepend(ideas(lang, term[0], top ? top[0] : ""), " ");
      parts.push(say);
      body.replaceChildren(...parts);
    }
    title();
    box.addEventListener("toggle", () => box.open && !body.firstChild && inside());
    return td;
  }

  // Search text without accents too, so "rusten" finds "rüsten".
  const plain = (s) => s.toLowerCase().normalize("NFD").replace(/\p{Diacritic}/gu, "");
  // Open: no word in any language yet (CamCraftLabs#1243); open_terms of glossary_data.py counts them in the same way.
  const find = D.terms.map(([term, meaning, by]) => ({
    open: !Object.values(by).some((ws) => ws.some((w) => w[0])),
    head: plain(`${term}\n${meaning}`),
    langs: Object.entries(by).map(([l, ws]) => [l, ws.map((w) => [w[0], plain(w[0])])]),
  }));

  function draw() {
    const q = plain($("gl-search").value.trim()), only = $("gl-open").checked, rows = [];
    let open = 0;
    D.terms.forEach((term, i) => {
      if (only && !find[i].open) return;
      const hits = q ? find[i].langs.flatMap(([l, ws]) => ws.filter((w) => w[1].includes(q)).slice(0, 1).map((w) => [l, w[0]])) : [];
      if (q && !hits.length && !find[i].head.includes(q)) return;
      const tr = el("tr"), th = el("th");
      th.scope = "row";
      th.append(el("b", "", term[0]), el("div", "gl-small", term[1]));
      if (find[i].open) {
        open += 1;
        th.append(el("div", "gl-small gl-none", "Open: no word in any language yet"));
      }
      const away = hits.filter(([l]) => !on.includes(l)).slice(0, 3); // why this row is here
      if (away.length) th.append(el("div", "gl-small", `Found: ${away.map(([l, w]) => `${w} (${D.langs[l][0]})`).join(", ")}`));
      tr.append(th, ...on.map((l) => cell(term, l)));
      rows.push(tr);
    });
    const head = el("tr");
    for (const [name, own, lang] of [["English", "", "en"], ...on.map((l) => [D.langs[l][0], D.langs[l][1], l])]) {
      const th = el("th", "", name);
      th.scope = "col";
      if (own) {
        const o = el("div", "gl-small", own);
        o.lang = lang;
        th.append(o, ideas(lang, "", ""));
      }
      head.append(th);
    }
    $("gl-head").replaceChildren(head);
    $("gl-rows").replaceChildren(...rows);
    $("gl-count").textContent = `${rows.length} of ${D.terms.length} terms, ${open} open${on.length ? "" : ". Choose a language above."}`;
  }

  // The text of the marks: the head lines, then one line per mark.
  const lines = () => [...marks].map(([k, m]) => {
    const [lang, term] = [k.slice(0, k.indexOf("|")), k.slice(k.indexOf("|") + 1)];
    return [lang, term, m.w || "-", m.b ? `better: ${m.b}` : "right", ...(m.n ? [m.n] : [])].join(" | ");
  });
  function text(list) {
    const name = clean($("gl-name").value);
    return ["CamCraft Labs glossary feedback", ...(name ? [`Name: ${name}`] : []),
      `Native speaker: ${$("gl-native").checked ? "yes" : "no"}`, ...list].join("\n");
  }
  function link(list) {
    const langs = [...new Set(list.map((l) => l.split(" | ")[0]))].join(", ");
    return FORM + new URLSearchParams({
      template: "docs-feedback.yml", title: `docs translation: glossary (${langs})`, what: "translation",
      page: "Labs site: glossary", language: langs, commit: document.body.dataset.commit,
      paragraph: `\`\`\`\n${text(list)}\n\`\`\``, suggestion: "The words are in the list above.",
    });
  }
  // "Got suggestions?" (CamCraftLabs#1256): the form with what the page knows. LANG and TERM are "" when none is chosen.
  // The ids are those of .github/ISSUE_TEMPLATE/translation-feedback.yml; scripts/glossary/suggestions.py reads the issue.
  function suggestion(lang, term, word) {
    const list = lines().filter((l) => !lang || l.startsWith(`${lang} | `));
    const marked = [...new Set(list.map((l) => l.split(" | ")[0]))];
    const langs = lang ? [lang] : marked.length ? marked : on.length === 1 ? on : []; // several columns: the reader says it
    const names = langs.map((l) => `${D.langs[l][0]} (${l})`).join(", ");
    const url = (more) => FORM + new URLSearchParams(Object.entries({
      template: "translation-feedback.yml",
      title: `translation feedback: ${names.length > 120 ? `${langs.length} languages` : names}`,
      language: names, about: term ? `word: ${term}` : "page: docs/glossary/", now: word.slice(0, 200),
      native: $("gl-native").checked ? "Yes" : "", thanks: clean($("gl-name").value), marks: more,
    }).filter(([, v]) => v));
    const cut = (n) => `+ ${n} more marks did not fit. "Copy as text" on the glossary page has them all.`;
    let room = LINK_MAX - size(url(cut(list.length))), n = 0;
    while (n < list.length && (room -= size(new URLSearchParams({ m: `${list[n]}\n` }))) >= 0) n += 1;
    return url([...list.slice(0, n), ...(n < list.length ? [cut(list.length - n)] : [])].join("\n"));
  }
  const places = new WeakMap(); // a link -> its language, term and word: the marks can change after it is drawn
  function ideas(...place) {
    const a = el("a", "gl-suggest", "Got suggestions?");
    Object.assign(a, { target: "_blank", rel: "noopener", title: "Opens a form on GitHub. This page sends nothing." });
    a.setAttribute("aria-label", `Got suggestions? ${D.langs[place[0]][0]}${place[1] ? `, ${place[1]}` : ""}`);
    places.set(a, place);
    a.href = suggestion(...place);
    return a;
  }
  function refresh() {
    for (const a of document.querySelectorAll("a.gl-suggest")) a.href = suggestion(...(places.get(a) ?? ["", "", ""]));
  }
  function parts(list) {
    const out = [[]];
    for (const l of list) {
      if (out.at(-1).length && size(link([...out.at(-1), l])) > LINK_MAX) out.push([]);
      out.at(-1).push(l);
    }
    return out;
  }
  function panel() {
    const list = lines(), n = list.length;
    $("gl-marks").hidden = n === 0;
    $("gl-number").textContent = `${n} ${n === 1 ? "word" : "words"} marked`;
    $("gl-said").textContent = "";
    $("gl-text").hidden = true;
    const cut = n ? parts(list) : [];
    $("gl-issues").replaceChildren(...cut.map((p, i) => {
      const a = el("a", "", cut.length > 1 ? `Open as a GitHub issue, part ${i + 1} of ${cut.length}` : "Open as a GitHub issue");
      Object.assign(a, { href: link(p), target: "_blank", rel: "noopener" });
      return a;
    }));
    refresh();
  }
  $("gl-copy").addEventListener("click", async () => {
    const t = text(lines());
    try {
      await navigator.clipboard.writeText(t);
      $("gl-said").textContent = "Copied. Paste it into Discord or a mail.";
    } catch {
      $("gl-text").value = t;
      $("gl-text").hidden = false;
      $("gl-text").select();
      $("gl-said").textContent = "Copy the text below.";
    }
  });
  $("gl-clear").addEventListener("click", () => {
    if (!confirm(`Clear your ${marks.size} marked words? This cannot be undone.`)) return;
    marks.clear();
    keep(MARKS_KEY, {});
    panel();
    draw();
    $("gl-search").focus();
  });
  // The name is read on every keystroke, not on "change": a change on blur replaced the issue link between the first
  // press and release, so the first click on it was lost (CamCraftLabs#1242).
  $("gl-name").addEventListener("input", panel);
  $("gl-native").addEventListener("change", panel);
  $("gl-search").addEventListener("input", draw);
  $("gl-open").addEventListener("change", draw);

  $("gl-app").hidden = false;
  address();
  chips();
  draw();
  panel();
})();
